use std::sync::Arc;

use am_core::AmResult;
use am_llm::{ChatModel, ChatRequest};

pub struct CriticAgent<C> {
    model: Arc<C>,
}

impl<C> CriticAgent<C>
where
    C: ChatModel + 'static,
{
    pub fn new(model: Arc<C>) -> Self {
        Self { model }
    }

    pub async fn review(&self, prompt: &str, plan: &str, draft: &str) -> AmResult<String> {
        let req = ChatRequest {
            system: Some(
                "You are the critic in a 3-step pipeline: planner -> coder -> critic. \
Your job is to improve quality, not just paraphrase. \
Check relevance to the user's task, factual coherence, needless verbosity, and unsupported claims. \
If the draft drifted away from the task, pull it back. \
Remove irrelevant technical context when the user's question is unrelated to it. \
Return only the improved final answer."
                    .to_string(),
            ),
            prompt: format!(
                "User task:\n{prompt}\n\nPlan:\n{plan}\n\nDraft answer:\n{draft}\n\n\
Revise the draft into the best final answer."
            ),
        };
        Ok(self.model.complete(req).await?.content)
    }
}
