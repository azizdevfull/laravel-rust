use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct PostForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::query()
        .latest(Post::created_at)
        .order_by(Post::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Posts/Index", props! { posts }))
}

pub async fn create() -> Page {
    inertia::render("Posts/Create", props! {})
}

pub async fn store(Valid(input): Valid<PostForm>) -> laravel::Result<Redirect> {
    let post = create!(Post { ..input }).await?;

    inertia::flash("toast", "Post created.")?;

    Ok(redirect!(show, &post))
}

pub async fn show(post: Post) -> Page {
    inertia::render("Posts/Show", props! { post })
}

pub async fn edit(post: Post) -> Page {
    inertia::render("Posts/Edit", props! { post })
}

pub async fn update(mut post: Post, Valid(input): Valid<PostForm>) -> laravel::Result<Redirect> {
    update!(post { ..input }).await?;

    inertia::flash("toast", "Post updated.")?;

    Ok(redirect!(show, &post))
}

pub async fn destroy(post: Post) -> laravel::Result<Redirect> {
    post.delete().await?;

    inertia::flash("toast", "Post deleted.")?;

    Ok(redirect!(index))
}
