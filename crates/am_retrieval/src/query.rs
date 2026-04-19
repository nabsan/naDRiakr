#[derive(Debug, Clone)]
pub struct RetrievalQuery {
    pub user_id: String,
    pub tag: String,
    pub top_k: usize,
}
