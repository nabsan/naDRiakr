use std::sync::Arc;

use am_core::AmResult;
use am_llm::ChatModel;
use am_memory::MemoryRepository;

use crate::coder::CoderAgent;
use crate::critic::CriticAgent;
use crate::memory_actor::MemoryActor;
use crate::planner::PlannerAgent;

pub struct SolveRequest {
    pub task_id: String,
    pub prompt: String,
    pub user_id: String,
    pub recall_tag: Option<String>,
}

pub struct SolveResponse {
    pub task_id: String,
    pub plan: String,
    pub draft: String,
    pub final_answer: String,
    pub recalled_memories: Vec<String>,
}

pub struct Coordinator<C, R> {
    planner: PlannerAgent<C>,
    coder: CoderAgent<C>,
    critic: CriticAgent<C>,
    memory_actor: MemoryActor<R>,
}

impl<C, R> Coordinator<C, R>
where
    C: ChatModel + 'static,
    R: MemoryRepository + 'static,
{
    pub fn new(model: Arc<C>, repo: Arc<R>) -> Self {
        Self {
            planner: PlannerAgent::new(model.clone()),
            coder: CoderAgent::new(model.clone()),
            critic: CriticAgent::new(model),
            memory_actor: MemoryActor::new(repo),
        }
    }

    pub async fn solve(&self, request: SolveRequest) -> AmResult<SolveResponse> {
        let recalled_memories = match request.recall_tag.clone() {
            Some(tag) => self.memory_actor.recall_by_tag(request.user_id.clone(), tag, 5).await?,
            None => Vec::new(),
        };
        let plan = self.planner.plan(&request.prompt, &recalled_memories).await?;
        let draft = self
            .coder
            .draft(&request.prompt, &plan, &recalled_memories)
            .await?;
        let final_answer = self.critic.review(&request.prompt, &plan, &draft).await?;

        Ok(SolveResponse {
            task_id: request.task_id,
            plan,
            draft,
            final_answer,
            recalled_memories,
        })
    }
}
