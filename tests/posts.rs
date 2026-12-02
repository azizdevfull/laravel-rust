use app::http::handlers::posts;
use app::models::Post;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_index_lists_posts(app: Application) -> laravel::Result<()> {
    Post::factory().count(2).create().await?;

    app.get("/posts")
        .await
        .assert_inertia()
        .component("Posts/Index")
        .has_count("posts", 2);

    Ok(())
}

#[laravel::test]
async fn the_create_page_renders(app: Application) {
    app.get("/posts/create")
        .await
        .assert_inertia()
        .component("Posts/Create");
}

#[laravel::test]
async fn a_post_can_be_created(app: Application) -> laravel::Result<()> {
    app.post("/posts")
        .form([("title", "Hello"), ("body", "First post.")])
        .await
        .assert_redirect();

    app.assert_database_has("posts", json!({ "title": "Hello", "body": "First post." }))
        .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_post_requires_a_title_and_body(app: Application) {
    app.post("/posts")
        .form([("title", ""), ("body", "")])
        .await
        .assert_invalid(&["title", "body"]);

    app.assert_database_count("posts", 0).await;
}

#[laravel::test]
async fn a_post_can_be_shown(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get(route!(posts::show, &post)?)
        .await
        .assert_inertia()
        .component("Posts/Show")
        .equals("post.title", post.title.as_str());

    Ok(())
}

#[laravel::test]
async fn a_missing_post_is_not_found(app: Application) {
    app.get("/posts/999999").await.assert_not_found();
}

#[laravel::test]
async fn the_edit_page_renders(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get(route!(posts::edit, &post)?)
        .await
        .assert_inertia()
        .component("Posts/Edit")
        .equals("post.id", post.id);

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_updated(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.put(route!(posts::update, &post)?)
        .form([("title", "Updated"), ("body", "New body.")])
        .await
        .assert_redirect_to(route!(posts::show, &post)?);

    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.title, "Updated");
    assert_eq!(post.body, "New body.");

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_deleted(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.delete(route!(posts::destroy, &post)?)
        .await
        .assert_redirect_to(route!(posts::index)?);

    app.assert_model_missing(&post).await;

    Ok(())
}
