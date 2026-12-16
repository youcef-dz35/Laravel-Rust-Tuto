use laravel::prelude::*;
use crate::http::handlers::{links, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/links", links::index);
    route.get("/links/{id}", links::show);

    route.fallback(async || laravel::abort(404));
}