use std::sync::Arc;

use am_core::AmResult;
use am_llm::{ChatModel, ChatRequest};

pub struct PlannerAgent<C> {
    model: Arc<C>,
}

impl<C> PlannerAgent<C>
where
    C: ChatModel + 'static,
{
    pub fn new(model: Arc<C>) -> Self {
        Self { model }
    }

    pub async fn plan(&self, prompt: &str, memory_context: &[String]) -> AmResult<String> {
        let context = if memory_context.is_empty() {
            "No memory context available.".to_string()
        } else {
            memory_context
                .iter()
                .enumerate()
                .map(|(index, item)| format!("{}. {}", index + 1, item))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let req = ChatRequest {
            system: Some(
                "You are the planner in a 3-step pipeline: planner -> coder -> critic. \
Produce a short execution plan, not a full answer. \
Decide whether retrieved memory is relevant. \
If memory is irrelevant, say so clearly and ignore it. \
For non-technical or off-topic user tasks, do not force technical memory into the answer. \
If the user asks a normal knowledge question, answer that question directly rather than turning it into a coding task. \
Do not invent system capabilities that were not requested. \
Return plain text with exactly these headings: \
Task Understanding, Memory Relevance, Plan."
                    .to_string(),
            ),
            prompt: format!(
                "User task:\n{prompt}\n\nRetrieved memory candidates:\n{context}\n\n\
Write a concise plan with 2-5 actionable steps."
            ),
        };
        Ok(self.model.complete(req).await?.content)
    }
}
