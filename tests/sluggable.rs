//! A port of the PHP package's `BaseTests`, `UniqueTests`, `OnUpdateTests`, `StaticTests` and
//! `ScopeHelperTests`, where they map. Soft deletes, events, relation sources, `replicate` and
//! the `saved` event aren't ported (see the README).

mod common;

use common::*;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel_sluggable::{InvalidSlugAttribute, Slug, SlugService, SluggableScopeHelpers};

async fn post(title: &str) -> Post {
    create!(Post {
        title: title.to_owned()
    })
    .await
    .expect("a post")
}

fn slug(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or_default()
}

#[laravel::test(app = create)]
async fn test_simple_slug(_app: Application) -> laravel::Result<()> {
    assert_eq!(slug(&post("My First Post").await.slug), "my-first-post");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_accented_characters(_app: Application) -> laravel::Result<()> {
    assert_eq!(
        slug(&post("My Dinner With André & François").await.slug),
        "my-dinner-with-andre-francois"
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn test_multiple_source(_app: Application) -> laravel::Result<()> {
    let post = create!(PostWithMultipleSources {
        title: "A Post Title",
        subtitle: "A Subtitle"
    })
    .await?;
    assert_eq!(slug(&post.slug), "a-post-title-a-subtitle");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_leading_trailing_spaces(_app: Application) -> laravel::Result<()> {
    assert_eq!(slug(&post("\tMy First Post \r\n").await.slug), "my-first-post");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_custom_method(_app: Application) -> laravel::Result<()> {
    let post = create!(PostWithCustomMethod {
        title: "A Post Title",
        subtitle: "A Subtitle"
    })
    .await?;
    assert_eq!(slug(&post.slug), "eltit-tsop-a");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_custom_suffix(_app: Application) -> laravel::Result<()> {
    for i in 1..=20_u8 {
        let post = create!(PostWithCustomSuffix { title: "A Post Title" }).await?;
        if i == 1 {
            assert_eq!(slug(&post.slug), "a-post-title");
        } else {
            assert_eq!(slug(&post.slug), format!("a-post-title-{}", char::from(i + 95)));
        }
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn test_custom_separator(_app: Application) -> laravel::Result<()> {
    let post = create!(PostWithCustomSeparator { title: "A post title" }).await?;
    assert_eq!(slug(&post.slug), "a.post.title");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_reserved_word(_app: Application) -> laravel::Result<()> {
    let post = create!(PostWithReservedSlug { title: "Add" }).await?;
    assert_eq!(slug(&post.slug), "add-2");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_issue_5(_app: Application) -> laravel::Result<()> {
    let mut post = post("My first post").await;
    assert_eq!(slug(&post.slug), "my-first-post");
    update!(post {
        title: "My first post rocks",
        slug: None
    })
    .await?;
    assert_eq!(slug(&post.slug), "my-first-post-rocks");
    update!(post {
        title: "My first post",
        slug: None
    })
    .await?;
    assert_eq!(slug(&post.slug), "my-first-post");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_max_length(_app: Application) -> laravel::Result<()> {
    for i in 1..=20 {
        let post = create!(PostWithMaxLength {
            title: "A post with a really long title"
        })
        .await?;
        let expected = if i == 1 {
            "a-post".to_owned()
        } else {
            format!("a-post-{i}")
        };
        assert_eq!(slug(&post.slug), expected);
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn test_max_length_split_words(_app: Application) -> laravel::Result<()> {
    for i in 1..=20 {
        let post = create!(PostWithMaxLengthSplitWords {
            title: "A post with a really long title"
        })
        .await?;
        let expected = if i == 1 {
            "a-post-wit".to_owned()
        } else {
            format!("a-post-wit-{i}")
        };
        assert_eq!(slug(&post.slug), expected);
    }
    let post = create!(PostWithMaxLengthSplitWords {
        title: "It should work"
    })
    .await?;
    assert_eq!(slug(&post.slug), "it-should");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_does_not_need_slugging_when_slug_is_set(_app: Application) -> laravel::Result<()> {
    let mut post = create!(Post {
        title: "My first post",
        slug: "custom-slug"
    })
    .await?;
    assert_eq!(slug(&post.slug), "custom-slug");
    update!(post {
        title: "A new title",
        slug: "custom-slug-2"
    })
    .await?;
    assert_eq!(slug(&post.slug), "custom-slug-2");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_empty_source_generates_empty_slug(_app: Application) -> laravel::Result<()> {
    assert_eq!(post("").await.slug, None);
    Ok(())
}

#[laravel::test(app = create)]
async fn test_custom_engine(_app: Application) -> laravel::Result<()> {
    let post = create!(PostWithCustomEngine {
        title: "The quick brown fox jumps over the lazy dog"
    })
    .await?;
    assert_eq!(slug(&post.slug), "tha-qaack-brawn-fax-jamps-avar-tha-lazy-dag");
    let post = create!(PostWithCustomEngineOptions { title: "My First Post" }).await?;
    assert_eq!(slug(&post.slug), "My-First-Post");
    let post = create!(PostWithForeignRuleset {
        title: "Mia unua poŝto"
    })
    .await?;
    assert_eq!(slug(&post.slug), "mia-unua-posxto");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_empty_separator(_app: Application) -> laravel::Result<()> {
    let post = create!(PostWithEmptySeparator { title: "My Test Post" }).await?;
    assert_eq!(slug(&post.slug), "mytestpost");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_multiple_slugs(_app: Application) -> laravel::Result<()> {
    let post = create!(PostWithMultipleSlugs {
        title: "My Test Post",
        subtitle: "My Subtitle"
    })
    .await?;
    assert_eq!(slug(&post.slug), "my-test-post");
    assert_eq!(slug(&post.dummy), "my.subtitle");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_subscript_and_falsy(_app: Application) -> laravel::Result<()> {
    assert_eq!(
        slug(&post("RDA-125-15/30/45m³/h CAV").await.slug),
        "rda-125-15-30-45m3-h-cav"
    );
    assert_eq!(slug(&post("0").await.slug), "0");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_issue_527(_app: Application) -> laravel::Result<()> {
    let mut post = post("example title").await;
    assert_eq!(slug(&post.slug), "example-title");
    update!(post { slug: "0" }).await?;
    assert_eq!(slug(&post.slug), "0");
    update!(post { slug: "" }).await?;
    assert_eq!(slug(&post.slug), "example-title");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_primary_key_in_source_on_saving(_app: Application) -> laravel::Result<()> {
    // As PHP's `saving` event: the key doesn't exist yet on a create.
    let post = create!(PostWithIdSource { title: "My First Post" }).await?;
    assert_eq!(slug(&post.slug), "my-first-post");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_unique(_app: Application) -> laravel::Result<()> {
    for i in 1..=20 {
        let expected = if i == 1 {
            "a-post-title".to_owned()
        } else {
            format!("a-post-title-{i}")
        };
        assert_eq!(slug(&post("A post title").await.slug), expected);
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn test_unique_after_delete(_app: Application) -> laravel::Result<()> {
    let post1 = post("A post title").await;
    assert_eq!(slug(&post1.slug), "a-post-title");
    assert_eq!(slug(&post("A post title").await.slug), "a-post-title-2");
    post1.delete().await?;
    assert_eq!(slug(&post("A post title").await.slug), "a-post-title");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_custom_unique_query_scope(_app: Application) -> laravel::Result<()> {
    for (author, expected) in [
        (1, "my-first-post"),
        (1, "my-first-post-2"),
        (2, "my-first-post"),
        (2, "my-first-post-2"),
    ] {
        let post = create!(PostWithUniqueSlugConstraints {
            title: "My first post",
            author_id: author
        })
        .await?;
        assert_eq!(slug(&post.slug), expected);
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn test_first_unique_suffix(_app: Application) -> laravel::Result<()> {
    let post1 = create!(PostWithFirstUniqueSuffix { title: "A post title" }).await?;
    assert_eq!(slug(&post1.slug), "a-post-title");
    let post2 = create!(PostWithFirstUniqueSuffix { title: "A post title" }).await?;
    assert_eq!(slug(&post2.slug), "a-post-title-42");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_on_update(_app: Application) -> laravel::Result<()> {
    let mut post = post("My First Post").await;
    update!(post { title: "A New Title" }).await?;
    assert_eq!(slug(&post.slug), "my-first-post");
    update!(post {
        title: "A Newer Title",
        slug: None
    })
    .await?;
    assert_eq!(slug(&post.slug), "a-newer-title");

    let mut post = create!(PostWithOnUpdate { title: "My First Post" }).await?;
    update!(post { title: "A New Title" }).await?;
    assert_eq!(slug(&post.slug), "a-new-title");
    update!(post { subtitle: "A Subtitle" }).await?;
    assert_eq!(slug(&post.slug), "a-new-title");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_slug_does_not_change_if_source_does_not_change_multiple(_app: Application) -> laravel::Result<()> {
    let mut last = None;
    for _ in 0..4 {
        last = Some(create!(PostWithOnUpdate { title: "My First Post" }).await?);
    }
    let mut post4 = last.expect("four posts");
    assert_eq!(slug(&post4.slug), "my-first-post-4");
    update!(post4 { subtitle: "A Subtitle" }).await?;
    assert_eq!(slug(&post4.slug), "my-first-post-4");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_static_slug_generator(_app: Application) -> laravel::Result<()> {
    assert_eq!(
        SlugService::create_slug::<Post>(None, "slug", "My First Post", None).await?,
        "my-first-post"
    );
    post("My First Post").await;
    assert_eq!(
        SlugService::create_slug::<Post>(None, "slug", "My First Post", None).await?,
        "my-first-post-2"
    );
    let config = Slug::new(Post::slug).separator(".");
    assert_eq!(
        SlugService::create_slug::<Post>(None, "slug", "My First Post", Some(config)).await?,
        "my.first.post"
    );

    let error = SlugService::create_slug::<Post>(None, "title", "My First Post", None)
        .await
        .unwrap_err();
    assert!(error.is::<InvalidSlugAttribute>());
    let config = Slug::new(Post::dummy).separator("_");
    assert_eq!(
        SlugService::create_slug::<Post>(None, "dummy", "My First Post", Some(config)).await?,
        "my_first_post"
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn test_slug_service_forces(_app: Application) -> laravel::Result<()> {
    let mut post = post("My first post").await;
    post.title = "Changed".to_owned();
    assert!(!SlugService::slug(&mut post, false).await?);
    assert!(SlugService::slug(&mut post, true).await?);
    assert_eq!(slug(&post.slug), "changed");
    Ok(())
}

#[laravel::test(app = create)]
async fn test_scope_helpers(_app: Application) -> laravel::Result<()> {
    assert_eq!(PostWithScopeHelpers::slug_key_name(), "slug");
    let post = create!(PostWithScopeHelpers {
        title: "My first post",
        subtitle: "Other"
    })
    .await?;
    create!(PostWithScopeHelpers {
        title: "My second post"
    })
    .await?;
    assert_eq!(post.slug_key().as_deref(), Some("my-first-post"));

    let found = PostWithScopeHelpers::find_by_slug("my-first-post")
        .await?
        .expect("the post");
    assert_eq!(found.id, post.id);
    assert_eq!(PostWithScopeHelpers::where_slug("my-second-post").get().await?.len(), 1);
    assert!(PostWithScopeHelpers::find_by_slug("not-there").await?.is_none());
    assert!(PostWithScopeHelpers::find_by_slug_or_fail("not-there").await.is_err());
    assert_eq!(
        PostWithScopeHelpers::find_by_slug_or_fail("my-first-post").await?.id,
        post.id
    );
    Ok(())
}
