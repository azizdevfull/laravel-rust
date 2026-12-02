use app::models::Post;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_index_paginates_posts(app: Application) -> laravel::Result<()> {
    Post::factory().count(3).create().await?;

    app.get("/api/posts").await.assert_ok().assert_json_count_at("data", 3);

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_created(app: Application) {
    app.post("/api/posts")
        .json(json!({ "title": "Hello", "body": "First post." }))
        .await
        .assert_created()
        .assert_json_path("title", "Hello");

    app.assert_database_has("posts", json!({ "title": "Hello", "body": "First post." }))
        .await;
}

#[laravel::test]
async fn creating_a_post_requires_a_title_and_body(app: Application) {
    app.post("/api/posts")
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["title", "body"]);
}

#[laravel::test]
async fn a_post_can_be_shown(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get(format!("/api/posts/{}", post.id))
        .await
        .assert_ok()
        .assert_json_path("id", post.id)
        .assert_json_path("title", post.title.as_str());

    Ok(())
}

#[laravel::test]
async fn a_missing_post_is_not_found(app: Application) {
    app.get("/api/posts/999999").await.assert_not_found();
}

#[laravel::test]
async fn a_patch_only_changes_the_sent_fields(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.patch(format!("/api/posts/{}", post.id))
        .json(json!({ "title": "Updated" }))
        .await
        .assert_ok()
        .assert_json_path("title", "Updated")
        .assert_json_path("body", post.body.as_str());

    Ok(())
}

#[laravel::test]
async fn a_post_can_be_deleted(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.delete(format!("/api/posts/{}", post.id)).await.assert_no_content();

    app.assert_model_missing(&post).await;

    Ok(())
}
