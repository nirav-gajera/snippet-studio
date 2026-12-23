use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn root() -> Redirect {
    Redirect::to("/studio")
}

pub async fn show() -> Page {
    inertia::render("Studio", props! {})
}
