//! Windows WASAPI shared-mode loopback → PCM16 LE mono 16 kHz, same payload as `deepgram_stt_push_pcm`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc::UnboundedSender;

#[cfg(windows)]
mod win {
    use super::*;

    use windows::core::HRESULT;
    use windows::Win32::Foundation::S_FALSE;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
        MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };

    /// `WAVE_FORMAT_IEEE_FLOAT` — mix format is typically float32.
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
    /// `WAVE_FORMAT_EXTENSIBLE`
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;

    const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: windows::core::GUID =
        windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

    const REFTIMES_PER_SEC: i64 = 10_000_000;
    /// ~40 ms of 16 kHz mono per chunk.
    const OUT_CHUNK_SAMPLES: usize = 1280;

    struct MonoResampler {
        input_rate: f32,
        mono: Vec<f32>,
        pos: f32,
    }

    impl MonoResampler {
        fn new(input_rate: u32) -> Self {
            Self {
                input_rate: input_rate as f32,
                mono: Vec::with_capacity(8192),
                pos: 0.0,
            }
        }

        fn push_interleaved_f32(&mut self, interleaved: &[f32], channels: usize) {
            match channels {
                1 => self.mono.extend_from_slice(interleaved),
                2 => {
                    for ch in interleaved.chunks_exact(2) {
                        self.mono.push((ch[0] + ch[1]) * 0.5);
                    }
                }
                n => {
                    for chunk in interleaved.chunks_exact(n) {
                        let s: f32 = chunk.iter().sum::<f32>() / n as f32;
                        self.mono.push(s);
                    }
                }
            }
        }

        fn push_silent_frames(&mut self, frames: u32) {
            self.mono.resize(self.mono.len() + frames as usize, 0.0);
        }

        fn pop_pcm16_16k_chunk(&mut self) -> Vec<u8> {
            let step = self.input_rate / 16_000.0;
            let mut out_i16: Vec<i16> = Vec::with_capacity(OUT_CHUNK_SAMPLES);

            while out_i16.len() < OUT_CHUNK_SAMPLES {
                let idx = self.pos.floor() as usize;
                if idx + 1 >= self.mono.len() {
                    break;
                }
                let t = self.pos - idx as f32;
                let s0 = self.mono[idx];
                let s1 = self.mono[idx + 1];
                let s = s0 * (1.0 - t) + s1 * t;
                out_i16.push((s.clamp(-1.0, 1.0) * 32767.0) as i16);
                self.pos += step;
            }

            if out_i16.is_empty() {
                return Vec::new();
            }

            let consumed = self.pos.floor() as usize;
            if consumed > 0 && consumed < self.mono.len() {
                self.mono.drain(0..consumed);
                self.pos -= consumed as f32;
            } else if consumed >= self.mono.len() && !self.mono.is_empty() {
                self.mono.clear();
                self.pos = 0.0;
            }

            let mut bytes = Vec::with_capacity(out_i16.len() * 2);
            for s in out_i16 {
                bytes.extend_from_slice(&s.to_le_bytes());
            }
            bytes
        }
    }

    fn com_init() -> Result<(), String> {
        unsafe {
            let hr: HRESULT = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr.is_ok() || hr == S_FALSE {
                Ok(())
            } else {
                Err(format!("CoInitializeEx: {hr:?}"))
            }
        }
    }

    /// Returns `(is_float32, channels, sample_rate)`.
    unsafe fn describe_mix_format(wfx: *const WAVEFORMATEX) -> Result<(bool, u16, u32), String> {
        if wfx.is_null() {
            return Err("GetMixFormat returned null".into());
        }
        let tag = (*wfx).wFormatTag;
        let ch = (*wfx).nChannels;
        let rate = (*wfx).nSamplesPerSec;
        let bits = (*wfx).wBitsPerSample;

        if tag == WAVE_FORMAT_IEEE_FLOAT && bits == 32 {
            return Ok((true, ch, rate));
        }
        if tag == WAVE_FORMAT_EXTENSIBLE {
            let wx: *const WAVEFORMATEXTENSIBLE = wfx.cast();
            let sub = (*wx).SubFormat;
            if sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT && bits == 32 {
                return Ok((true, ch, rate));
            }
            return Err(format!(
                "Неподдерживаемый WAVEFORMATEXTENSIBLE (подтип {sub:?}, {bits} бит)."
            ));
        }
        Err(format!(
            "Неподдерживаемый формат микса WASAPI (tag={tag}, bits={bits}). Нужен IEEE float 32-bit."
        ))
    }

    pub fn run_loopback(audio_tx: UnboundedSender<Vec<u8>>, cancel: Arc<AtomicBool>) -> Result<(), String> {
        com_init().map_err(|e| format!("COM: {e}"))?;

        let result = (|| -> Result<(), String> {
            unsafe {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                        .map_err(|e| format!("MMDeviceEnumerator: {e}"))?;
                let device = enumerator
                    .GetDefaultAudioEndpoint(eRender, eConsole)
                    .map_err(|e| format!("Нет устройства вывода по умолчанию: {e}"))?;
                let audio_client: IAudioClient = device
                    .Activate(CLSCTX_ALL, None)
                    .map_err(|e| format!("IAudioClient Activate: {e}"))?;

                let mix_format = audio_client
                    .GetMixFormat()
                    .map_err(|e| format!("GetMixFormat: {e}"))?;

                let (is_f32, channels, rate) = describe_mix_format(mix_format)?;
                if !is_f32 {
                    return Err("Ожидался float32 mix format.".into());
                }
                if channels == 0 || rate == 0 {
                    return Err("Некорректные параметры канала/частоты.".into());
                }

                audio_client
                    .Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        AUDCLNT_STREAMFLAGS_LOOPBACK,
                        REFTIMES_PER_SEC,
                        0,
                        mix_format,
                        None,
                    )
                    .map_err(|e| format!("IAudioClient::Initialize (loopback): {e}"))?;

                let capture: IAudioCaptureClient = audio_client
                    .GetService()
                    .map_err(|e| format!("IAudioCaptureClient: {e}"))?;

                audio_client
                    .Start()
                    .map_err(|e| format!("IAudioClient::Start: {e}"))?;

                let mut resampler = MonoResampler::new(rate);

                while !cancel.load(Ordering::SeqCst) {
                    let packet = capture
                        .GetNextPacketSize()
                        .map_err(|e| format!("GetNextPacketSize: {e}"))?;
                    if packet == 0 {
                        std::thread::sleep(Duration::from_millis(3));
                        continue;
                    }

                    let mut data_ptr: *mut u8 = std::ptr::null_mut();
                    let mut frames: u32 = 0;
                    let mut flags: u32 = 0;
                    capture
                        .GetBuffer(
                            &mut data_ptr,
                            &mut frames,
                            &mut flags,
                            None,
                            None,
                        )
                        .map_err(|e| format!("GetBuffer: {e}"))?;

                    if frames > 0 {
                        let silent =
                            (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;
                        if silent {
                            resampler.push_silent_frames(frames);
                        } else if !data_ptr.is_null() {
                            let sample_count = (frames as usize) * (channels as usize);
                            let float_slice: &[f32] =
                                std::slice::from_raw_parts(data_ptr.cast::<f32>(), sample_count);
                            resampler.push_interleaved_f32(float_slice, channels as usize);
                        }

                        while !cancel.load(Ordering::SeqCst) {
                            let chunk = resampler.pop_pcm16_16k_chunk();
                            if chunk.is_empty() {
                                break;
                            }
                            if audio_tx.send(chunk).is_err() {
                                break;
                            }
                        }
                    }

                    capture
                        .ReleaseBuffer(frames)
                        .map_err(|e| format!("ReleaseBuffer: {e}"))?;

                    if audio_tx.is_closed() {
                        break;
                    }
                }

                let _ = audio_client.Stop();
                CoTaskMemFree(Some(mix_format.cast()));
                Ok(())
            }
        })();

        unsafe {
            CoUninitialize();
        }
        result
    }
}

#[cfg(windows)]
pub fn spawn_loopback_thread(
    audio_tx: UnboundedSender<Vec<u8>>,
    cancel: Arc<AtomicBool>,
) -> Result<std::thread::JoinHandle<()>, String> {
    Ok(std::thread::spawn(move || {
        if let Err(e) = win::run_loopback(audio_tx, cancel) {
            eprintln!("wasapi loopback: {e}");
        }
    }))
}

#[cfg(not(windows))]
pub fn spawn_loopback_thread(
    _audio_tx: UnboundedSender<Vec<u8>>,
    _cancel: Arc<AtomicBool>,
) -> Result<std::thread::JoinHandle<()>, String> {
    Err("WASAPI loopback доступен только на Windows.".into())
}
