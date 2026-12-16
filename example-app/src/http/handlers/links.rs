use laravel::prelude::*;

// GET /links
pub async fn index() -> &'static str {
    "All my links"
}

// GET /links/{id}
pub async fn show(Params(id): Params<u64>) -> String {
    format!("Link number {id}")
}