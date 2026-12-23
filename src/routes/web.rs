use laravel::prelude::*;

use crate::http::handlers::{studio, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/studio", studio::show);

    route.fallback(async || laravel::abort(404));
}
