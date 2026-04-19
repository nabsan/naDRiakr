use std::sync::Arc;

use am_core::AmResult;
use am_llm::{ChatModel, ChatRequest};

pub struct CoderAgent<C> {
    model: Arc<C>,
}

impl<C> CoderAgent<C>
where
    C: ChatModel + 'static,
{
    pub fn new(model: Arc<C>) -> Self {
        Self { model }
    }

    pub async fn draft(
        &self,
        prompt: &str,
        plan: &str,
        memory_context: &[String],
    ) -> AmResult<String> {
        let context = if memory_context.is_empty() {
            "No memory context was used.".to_string()
        } else {
            memory_context.join("\n")
        };
        let req = ChatRequest {
            system: Some(
                "You are the coder in a 3-step pipeline: planner -> coder -> critic. \
Write the first full answer draft. \
Follow the plan closely. \
Use retrieved memory only if the planner marked it relevant. \
If the planner says memory is irrelevant, do not use it at all. \
If the user asked a simple knowledge question, answer it directly instead of reframing it as software work. \
Prefer concrete, direct language over general architecture fluff. \
Do not mention the pipeline or your internal role."
                    .to_string(),
            ),
            prompt: format!(
                "User task:\n{prompt}\n\nPlan:\n{plan}\n\nRetrieved memory:\n{context}\n\n\
Write the answer draft only."
            ),
        };
        Ok(self.model.complete(req).await?.content)
    }
}
