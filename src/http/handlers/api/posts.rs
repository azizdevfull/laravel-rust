use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct NewPost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct PostChanges {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(required)]
    pub body: Sometimes<String>,
}

pub async fn index() -> laravel::Result<Json<Paginator<Post>>> {
    let posts = Post::query().order_by(Post::id.desc()).paginate(15).await?;

    Ok(Json(posts))
}

pub async fn store(Valid(input): Valid<NewPost>) -> laravel::Result<Created<Post>> {
    let post = create!(Post { ..input }).await?;

    Ok(Created(post))
}

pub async fn show(post: Post) -> Json<Post> {
    Json(post)
}

pub async fn update(mut post: Post, Valid(input): Valid<PostChanges>) -> laravel::Result<Json<Post>> {
    update!(post { ..input }).await?;

    Ok(Json(post))
}

pub async fn destroy(post: Post) -> laravel::Result<NoContent> {
    post.delete().await?;

    Ok(NoContent)
}
