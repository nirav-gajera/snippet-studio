use laravel::prelude::*;
use laravel::view::View;

use crate::studio::{self, StudioRequest};

pub async fn root() -> Redirect {
    Redirect::to("/studio")
}

pub async fn show() -> View {
    view("studio", ())
}

pub async fn preview(request: Request) -> laravel::Result<Json<studio::PreviewResponse>> {
    Ok(Json(studio::response(request.json::<StudioRequest>()?)))
}
