pub fn blend_score(tag_match: f32, recency_score: f32, semantic_score: f32) -> f32 {
    tag_match * 0.4 + recency_score * 0.2 + semantic_score * 0.4
}
