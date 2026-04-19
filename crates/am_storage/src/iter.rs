pub fn sort_lexicographically(items: &mut [(Vec<u8>, Vec<u8>)]) {
    items.sort_by(|left, right| left.0.cmp(&right.0));
}
