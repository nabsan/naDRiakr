use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use am_agent::{Coordinator, SolveRequest};
use am_cluster::{ClusterHandle, ClusterSupervisor};
use am_core::{AmError, AppConfig, UserId};
use am_llm::{MockSummarizer, OllamaChatModel};
use am_memory::{
    ClusterMemoryRepository, ConversationTurn, EpisodicMemory, MemoryRepository, MemoryService,
    Role,
};
use am_storage::MemKvEngine;
#[cfg(feature = "rocksdb-backend")]
use am_storage::RocksDbEngine;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tracing::info;

type AppResult<T> = Result<Json<T>, AppError>;

#[derive(Clone)]
struct AppState {
    cluster: Arc<ClusterHandle>,
    repo: Arc<ClusterMemoryRepository>,
    coordinator: Arc<Coordinator<OllamaChatModel, ClusterMemoryRepository>>,
}

#[derive(Debug)]
struct AppError {
    status: StatusCode,
    message: String,
}

impl AppError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl From<AmError> for AppError {
    fn from(value: AmError) -> Self {
        let status = match value {
            AmError::NotFound(_) => StatusCode::NOT_FOUND,
            AmError::Conflict(_) => StatusCode::CONFLICT,
            AmError::Storage(_) | AmError::Cluster(_) | AmError::Fatal(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
            AmError::Llm(_) => StatusCode::BAD_GATEWAY,
            AmError::Serialization(_) => StatusCode::BAD_REQUEST,
        };
        Self::new(status, value.to_string())
    }
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let body = Json(ErrorResponse {
            error: self.message,
        });
        (self.status, body).into_response()
    }
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    node_id: String,
    partitions: u16,
}

#[derive(Deserialize)]
struct KvPutRequest {
    cf: String,
    key: String,
    value: String,
    routing_key: Option<String>,
}

#[derive(Serialize)]
struct KvWriteResponse {
    ok: bool,
    partition: u16,
}

#[derive(Deserialize)]
struct KvGetRequest {
    cf: String,
    key: String,
    routing_key: Option<String>,
}

#[derive(Serialize)]
struct KvGetResponse {
    found: bool,
    value: Option<String>,
    partition: u16,
}

#[derive(Deserialize)]
struct KvScanRequest {
    cf: String,
    prefix: String,
    routing_key: Option<String>,
}

#[derive(Serialize)]
struct KvEntry {
    key: String,
    value: String,
}

#[derive(Serialize)]
struct KvScanResponse {
    entries: Vec<KvEntry>,
    partition: u16,
}

#[derive(Deserialize)]
struct AppendTurnRequest {
    session_id: String,
    turn_id: Option<String>,
    role: String,
    text: String,
    ts_unix_ms: Option<i64>,
}

#[derive(Deserialize)]
struct PutEpisodeRequest {
    user_id: String,
    memory_id: String,
    summary: String,
    tags: Vec<String>,
    source_turn_ids: Vec<String>,
    ts_unix_ms: Option<i64>,
}

#[derive(Deserialize)]
struct SolveApiRequest {
    task_id: Option<String>,
    prompt: String,
    user_id: String,
    recall_tag: Option<String>,
    session_id: Option<String>,
    persist_turns: Option<bool>,
}

#[derive(Serialize)]
struct SolveApiResponse {
    task_id: String,
    recalled_memories: Vec<String>,
    plan: String,
    draft: String,
    final_answer: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .with_target(false)
        .init();

    let config = AppConfig::default();
    let cluster = Arc::new(ClusterSupervisor::start(build_engine(&config)?, config.cluster.clone()).await?);
    let repo = Arc::new(ClusterMemoryRepository::new(cluster.clone()));
    let service = Arc::new(MemoryService::new(repo.clone(), Arc::new(MockSummarizer)));
    maybe_seed_demo(repo.clone(), service.clone()).await?;

    let state = AppState {
        cluster,
        repo: repo.clone(),
        coordinator: Arc::new(Coordinator::new(Arc::new(build_chat_model()), repo)),
    };

    let addr = std::env::var("AM_APP_BIND")
        .ok()
        .and_then(|value| value.parse::<SocketAddr>().ok())
        .unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], 18080)));

    let app = Router::new()
        .route("/health", get(health))
        .route("/kv/put", post(kv_put))
        .route("/kv/get", post(kv_get))
        .route("/kv/delete", post(kv_delete))
        .route("/kv/scan", post(kv_scan))
        .route("/memory/turns", post(memory_turns))
        .route("/memory/episodes", post(memory_episodes))
        .route("/agent/solve", post(agent_solve))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("am_app daemon listening on http://{}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health(State(state): State<AppState>) -> AppResult<HealthResponse> {
    Ok(Json(HealthResponse {
        status: "ok",
        node_id: state.cluster.membership().local_node(),
        partitions: state.cluster.ring().partitions(),
    }))
}

async fn kv_put(
    State(state): State<AppState>,
    Json(request): Json<KvPutRequest>,
) -> AppResult<KvWriteResponse> {
    let routing = request.routing_key.unwrap_or_else(|| request.key.clone());
    let partition = state.cluster.ring().locate(routing.as_bytes());
    state
        .cluster
        .put_routed(
            routing.as_bytes(),
            &request.cf,
            request.key.into_bytes(),
            request.value.into_bytes(),
        )
        .await?;
    Ok(Json(KvWriteResponse {
        ok: true,
        partition,
    }))
}

async fn kv_get(
    State(state): State<AppState>,
    Json(request): Json<KvGetRequest>,
) -> AppResult<KvGetResponse> {
    let routing = request.routing_key.unwrap_or_else(|| request.key.clone());
    let partition = state.cluster.ring().locate(routing.as_bytes());
    let value = state
        .cluster
        .get_routed(routing.as_bytes(), &request.cf, request.key.into_bytes())
        .await?;
    Ok(Json(KvGetResponse {
        found: value.is_some(),
        value: value.map(utf8_string),
        partition,
    }))
}

async fn kv_delete(
    State(state): State<AppState>,
    Json(request): Json<KvGetRequest>,
) -> AppResult<KvWriteResponse> {
    let routing = request.routing_key.unwrap_or_else(|| request.key.clone());
    let partition = state.cluster.ring().locate(routing.as_bytes());
    state
        .cluster
        .delete_routed(routing.as_bytes(), &request.cf, request.key.into_bytes())
        .await?;
    Ok(Json(KvWriteResponse {
        ok: true,
        partition,
    }))
}

async fn kv_scan(
    State(state): State<AppState>,
    Json(request): Json<KvScanRequest>,
) -> AppResult<KvScanResponse> {
    let routing = request
        .routing_key
        .unwrap_or_else(|| request.prefix.clone());
    let partition = state.cluster.ring().locate(routing.as_bytes());
    let rows = state
        .cluster
        .scan_prefix_routed(routing.as_bytes(), &request.cf, request.prefix.into_bytes())
        .await?;
    Ok(Json(KvScanResponse {
        entries: rows
            .into_iter()
            .map(|(key, value)| KvEntry {
                key: utf8_string(key),
                value: utf8_string(value),
            })
            .collect(),
        partition,
    }))
}

async fn memory_turns(
    State(state): State<AppState>,
    Json(request): Json<AppendTurnRequest>,
) -> AppResult<KvWriteResponse> {
    let turn = ConversationTurn {
        session_id: request.session_id.clone(),
        turn_id: request.turn_id.unwrap_or_else(|| unique_id("turn")),
        role: parse_role(&request.role)?,
        text: request.text,
        ts_unix_ms: request.ts_unix_ms.unwrap_or_else(now_unix_ms),
    };
    let partition = state.cluster.ring().locate(turn.session_id.as_bytes());
    state.repo.append_turn(turn).await?;
    Ok(Json(KvWriteResponse {
        ok: true,
        partition,
    }))
}

async fn memory_episodes(
    State(state): State<AppState>,
    Json(request): Json<PutEpisodeRequest>,
) -> AppResult<KvWriteResponse> {
    let memory = EpisodicMemory {
        memory_id: request.memory_id,
        user_id: UserId(request.user_id.clone()),
        summary: request.summary,
        tags: request.tags,
        source_turn_ids: request.source_turn_ids,
        ts_unix_ms: request.ts_unix_ms.unwrap_or_else(now_unix_ms),
    };
    let partition = state.cluster.ring().locate(request.user_id.as_bytes());
    state.repo.put_memory(memory).await?;
    Ok(Json(KvWriteResponse {
        ok: true,
        partition,
    }))
}

async fn agent_solve(
    State(state): State<AppState>,
    Json(request): Json<SolveApiRequest>,
) -> AppResult<SolveApiResponse> {
    let task_id = request.task_id.unwrap_or_else(|| unique_id("task"));
    let response = state
        .coordinator
        .solve(SolveRequest {
            task_id: task_id.clone(),
            prompt: request.prompt.clone(),
            user_id: request.user_id.clone(),
            recall_tag: request.recall_tag.clone(),
        })
        .await?;

    if request.persist_turns.unwrap_or(true) {
        if let Some(session_id) = request.session_id {
            let ts = now_unix_ms();
            state
                .repo
                .append_turn(ConversationTurn {
                    session_id: session_id.clone(),
                    turn_id: unique_id("turn-user"),
                    role: Role::User,
                    text: request.prompt,
                    ts_unix_ms: ts,
                })
                .await?;
            state
                .repo
                .append_turn(ConversationTurn {
                    session_id,
                    turn_id: unique_id("turn-assistant"),
                    role: Role::Assistant,
                    text: response.final_answer.clone(),
                    ts_unix_ms: ts + 1,
                })
                .await?;
        }
    }

    Ok(Json(SolveApiResponse {
        task_id: response.task_id,
        recalled_memories: response.recalled_memories,
        plan: response.plan,
        draft: response.draft,
        final_answer: response.final_answer,
    }))
}

fn build_engine(config: &AppConfig) -> Result<Arc<dyn am_storage::KvEngine>, Box<dyn std::error::Error>> {
    #[cfg(feature = "rocksdb-backend")]
    {
        let engine = RocksDbEngine::open(&config.storage.data_dir)?;
        return Ok(Arc::new(engine));
    }

    #[cfg(not(feature = "rocksdb-backend"))]
    {
        let _ = config;
        Ok(Arc::new(MemKvEngine::default()))
    }
}

fn build_chat_model() -> OllamaChatModel {
    let endpoint =
        std::env::var("OLLAMA_ENDPOINT").unwrap_or_else(|_| "http://127.0.0.1:11434".to_string());
    let model = std::env::var("OLLAMA_MODEL").unwrap_or_else(|_| "mistral:latest".to_string());
    OllamaChatModel::new(endpoint, model)
}

async fn maybe_seed_demo(
    repo: Arc<ClusterMemoryRepository>,
    service: Arc<MemoryService<ClusterMemoryRepository, MockSummarizer>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let enabled = std::env::var("AM_SEED_DEMO")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if !enabled {
        return Ok(());
    }

    let turns = vec![
        ConversationTurn {
            session_id: "session-1".to_string(),
            turn_id: "turn-1".to_string(),
            role: Role::User,
            text: "We want a Riak-inspired memory substrate.".to_string(),
            ts_unix_ms: 1_710_000_000_000,
        },
        ConversationTurn {
            session_id: "session-1".to_string(),
            turn_id: "turn-2".to_string(),
            role: Role::Assistant,
            text: "Use partitions, vnodes, and a RocksDB backend.".to_string(),
            ts_unix_ms: 1_710_000_000_500,
        },
    ];

    for turn in turns.clone() {
        repo.append_turn(turn).await?;
    }

    let _memory = service
        .materialize_episode(
            UserId("demo-user".to_string()),
            "memory-1".to_string(),
            &turns,
            vec!["riak".to_string(), "storage".to_string()],
        )
        .await?;
    Ok(())
}

fn parse_role(role: &str) -> Result<Role, AppError> {
    match role.to_ascii_lowercase().as_str() {
        "user" => Ok(Role::User),
        "assistant" => Ok(Role::Assistant),
        "system" => Ok(Role::System),
        _ => Err(AppError::new(
            StatusCode::BAD_REQUEST,
            format!("unsupported role: {role}"),
        )),
    }
}

fn utf8_string(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).into_owned()
}

fn now_unix_ms() -> i64 {
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    duration.as_millis() as i64
}

fn unique_id(prefix: &str) -> String {
    format!("{prefix}-{}", now_unix_ms())
}
