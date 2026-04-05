//! Local session retention presets (R04): shape review export and in-app review display.
//! No automatic PII detection; no cloud policy engine. Unknown stored values fall back to default behavior.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetentionPreset {
    /// Full transcript, questions, hints, analytics in review and export.
    Default,
    /// Hide raw transcript in Review; export omits transcript. Questions and hints stay visible/exported.
    KeepSummaryDropTranscript,
    /// Export omits transcript; Review still shows transcript (local screen only).
    KeepTranscriptLocal,
    /// Review + export: costs, session metadata, question/hint structure without free-text bodies.
    MinimalSessionRecord,
}

impl RetentionPreset {
    pub const STORED_DEFAULT: &'static str = "default";
    pub const STORED_KEEP_SUMMARY: &'static str = "keep_summary_drop_transcript";
    pub const STORED_KEEP_LOCAL: &'static str = "keep_transcript_local";
    pub const STORED_MINIMAL: &'static str = "minimal_session_record";

    /// Strict parse for writes (create draft / update retention).
    pub fn parse_strict(raw: &str) -> Option<Self> {
        match raw.trim() {
            Self::STORED_DEFAULT => Some(Self::Default),
            Self::STORED_KEEP_SUMMARY => Some(Self::KeepSummaryDropTranscript),
            Self::STORED_KEEP_LOCAL => Some(Self::KeepTranscriptLocal),
            Self::STORED_MINIMAL => Some(Self::MinimalSessionRecord),
            _ => None,
        }
    }

    /// Lenient parse for reads (export / bundle): unknown → Default.
    pub fn parse_relaxed(raw: &str) -> Self {
        Self::parse_strict(raw).unwrap_or(Self::Default)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => Self::STORED_DEFAULT,
            Self::KeepSummaryDropTranscript => Self::STORED_KEEP_SUMMARY,
            Self::KeepTranscriptLocal => Self::STORED_KEEP_LOCAL,
            Self::MinimalSessionRecord => Self::STORED_MINIMAL,
        }
    }

    pub fn export_includes_transcript(self) -> bool {
        matches!(self, Self::Default)
    }

    pub fn export_includes_question_text(self) -> bool {
        !matches!(self, Self::MinimalSessionRecord)
    }

    pub fn export_includes_hint_bodies(self) -> bool {
        !matches!(self, Self::MinimalSessionRecord)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_accepts_known_ids() {
        assert_eq!(
            RetentionPreset::parse_strict("keep_transcript_local"),
            Some(RetentionPreset::KeepTranscriptLocal)
        );
        assert_eq!(RetentionPreset::parse_strict("unknown"), None);
    }

    #[test]
    fn relaxed_unknown_is_default() {
        assert_eq!(
            RetentionPreset::parse_relaxed("legacy-local-placeholder"),
            RetentionPreset::Default
        );
    }
}
