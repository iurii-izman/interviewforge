//! Optional observability hooks. Langfuse/Sentry stay off the critical path (see `docs/langfuse.md`).

/// Metadata for one completed LLM call (SQLite persistence + future Langfuse spans).
#[derive(Debug, Clone)]
#[allow(dead_code)] // Fields consumed when Langfuse HTTP is wired; kept stable for M11+.
pub struct LlmObservation {
    pub path_type: &'static str,
    pub session_id: String,
    pub detected_question_id: Option<String>,
    pub provider: String,
    pub model: String,
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub estimated_cost_usd: f64,
}

/// Called after tokens/cost are known and rows are written. No secrets; no required network I/O in M10.
///
/// When Langfuse is enabled (env vars set outside the repo), this is the single extension point to attach
/// traces without refactoring the LiteLLM client.
pub fn on_llm_completed(obs: &LlmObservation) {
    let _ = obs;
    if std::env::var("LANGFUSE_PUBLIC_KEY")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .is_none()
    {
        return;
    }
    // Milestone 10: intentionally no HTTP client — avoids partial/broken Langfuse wiring.
}
