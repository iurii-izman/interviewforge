//! Holds the active [`tauri::ipc::Channel`] endpoints for streaming (replaced on each register call).

use std::sync::Mutex;

use tauri::ipc::Channel;

use crate::stream_events::{
    CostStreamEvent, HintStreamEvent, StatusStreamEvent, TranscriptStreamEvent,
};

#[derive(Default, Clone)]
pub struct StreamHub {
    pub transcript: Option<Channel<TranscriptStreamEvent>>,
    pub hint: Option<Channel<HintStreamEvent>>,
    pub cost: Option<Channel<CostStreamEvent>>,
    pub status: Option<Channel<StatusStreamEvent>>,
}

pub type SharedStreamHub = Mutex<StreamHub>;
