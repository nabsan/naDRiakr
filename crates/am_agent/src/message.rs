#[derive(Debug, Clone)]
pub enum AgentMsg {
    SolveTask { task_id: String, prompt: String },
    Critique { task_id: String, draft: String },
    RecallMemory { task_id: String, query: String },
    MemoryFound { task_id: String, items: Vec<String> },
    LlmResult { task_id: String, content: String },
}
