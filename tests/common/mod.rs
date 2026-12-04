#![allow(dead_code)]

use laravel::model::model;
use laravel::prelude::*;
use laravel_sluggable::{Slug, SlugOptions, SlugSubject, Sluggable, SluggableScopeHelpers, Slugify, SlugifyOptions};

laravel::db::migrations!(fn migrations = "tests/database/migrations");

pub fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", "sqlite::memory:")])
        .with_providers(|providers| {
            providers.add(laravel_sluggable::SluggableServiceProvider);
        })
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

/// Declares a test model on the `posts` table with the given `sluggable()`.
macro_rules! post {
    ($name:ident, |$($slugs:tt)*) => {
        #[model(table = "posts", hooks)]
        pub struct $name {
            pub id: i32,
            pub title: String,
            pub subtitle: Option<String>,
            pub slug: Option<String>,
            pub dummy: Option<String>,
            pub author_id: Option<i32>,
        }

        impl Sluggable for $name {
            fn sluggable() -> Vec<Slug<Self>> {
                $($slugs)*
            }
        }

        laravel_sluggable::sluggable_hooks!($name);
    };
}

post!(Post, | vec![Slug::new(Post::slug).source(Post::title)]);
post!(PostWithMultipleSources, | vec![
    Slug::new(PostWithMultipleSources::slug)
        .source(PostWithMultipleSources::title)
        .source(PostWithMultipleSources::subtitle)
]);
post!(PostWithCustomMethod, | vec![Slug::new(PostWithCustomMethod::slug)
    .source(PostWithCustomMethod::title)
    .method(|source, separator| laravel::str::Str::slug_with(source, separator).chars().rev().collect())]);
post!(PostWithCustomSuffix, | vec![Slug::new(PostWithCustomSuffix::slug)
    .source(PostWithCustomSuffix::title)
    .unique_suffix(|_slug, _separator, list, _first| char::from(u8::try_from(list.len() + 96).unwrap()).to_string())]);
post!(PostWithCustomSeparator, | vec![Slug::new(PostWithCustomSeparator::slug)
    .source(PostWithCustomSeparator::title)
    .separator(".")]);
post!(PostWithReservedSlug, | vec![Slug::new(PostWithReservedSlug::slug)
    .source(PostWithReservedSlug::title)
    .reserved(["add", "add-1"])]);
post!(PostWithMaxLength, | vec![Slug::new(PostWithMaxLength::slug)
    .source(PostWithMaxLength::title)
    .max_length(10)]);
post!(PostWithMaxLengthSplitWords, | vec![Slug::new(PostWithMaxLengthSplitWords::slug)
    .source(PostWithMaxLengthSplitWords::title)
    .max_length(10)
    .max_length_keep_words(false)]);
post!(PostWithOnUpdate, | vec![Slug::new(PostWithOnUpdate::slug)
    .source(PostWithOnUpdate::title)
    .on_update(true)]);
post!(PostWithMultipleSlugs, | vec![
    Slug::new(PostWithMultipleSlugs::slug).source(PostWithMultipleSlugs::title),
    Slug::new(PostWithMultipleSlugs::dummy).source(PostWithMultipleSlugs::subtitle).separator("."),
]);
post!(PostWithFirstUniqueSuffix, | vec![Slug::new(PostWithFirstUniqueSuffix::slug)
    .source(PostWithFirstUniqueSuffix::title)
    .first_unique_suffix("42")]);
post!(PostWithCustomEngineOptions, | vec![Slug::new(PostWithCustomEngineOptions::slug)
    .source(PostWithCustomEngineOptions::title)
    .slug_engine_options(SlugifyOptions { lowercase: false, ..SlugifyOptions::default() })]);
post!(PostWithEmptySeparator, | vec![Slug::new(PostWithEmptySeparator::slug)
    .source(PostWithEmptySeparator::title)
    .separator("")]);
post!(PostWithIdSource, | vec![Slug::new(PostWithIdSource::slug)
    .source(PostWithIdSource::title)
    .source(PostWithIdSource::id)]);

#[model(table = "posts", hooks)]
pub struct PostWithCustomEngine {
    pub id: i32,
    pub title: String,
    pub slug: Option<String>,
}

impl Sluggable for PostWithCustomEngine {
    fn sluggable() -> Vec<Slug<Self>> {
        vec![Slug::new(PostWithCustomEngine::slug).source(PostWithCustomEngine::title)]
    }

    fn customize_slug_engine(engine: Slugify, _attribute: &str) -> Slugify {
        engine.add_rules([("e", "a"), ("i", "a"), ("o", "a"), ("u", "a")])
    }
}

laravel_sluggable::sluggable_hooks!(PostWithCustomEngine);

#[model(table = "posts", hooks)]
pub struct PostWithForeignRuleset {
    pub id: i32,
    pub title: String,
    pub slug: Option<String>,
}

impl Sluggable for PostWithForeignRuleset {
    fn sluggable() -> Vec<Slug<Self>> {
        vec![Slug::new(PostWithForeignRuleset::slug).source(PostWithForeignRuleset::title)]
    }

    fn customize_slug_engine(engine: Slugify, _attribute: &str) -> Slugify {
        engine.activate_rule_set("esperanto")
    }
}

laravel_sluggable::sluggable_hooks!(PostWithForeignRuleset);

#[model(table = "posts", hooks)]
pub struct PostWithUniqueSlugConstraints {
    pub id: i32,
    pub title: String,
    pub slug: Option<String>,
    pub author_id: Option<i32>,
}

impl Sluggable for PostWithUniqueSlugConstraints {
    fn sluggable() -> Vec<Slug<Self>> {
        vec![Slug::new(PostWithUniqueSlugConstraints::slug).source(PostWithUniqueSlugConstraints::title)]
    }

    fn with_unique_slug_constraints(
        query: laravel::db::Builder<Self>,
        model: &SlugSubject<'_, Self>,
        _attribute: &str,
        _config: &SlugOptions,
        _slug: &str,
    ) -> laravel::db::Builder<Self> {
        let author = model.get(Self::author_id).copied().flatten();
        query.filter(Self::author_id.eq(author))
    }
}

laravel_sluggable::sluggable_hooks!(PostWithUniqueSlugConstraints);

/// `PostShortConfigWithScopeHelpers` and `Post` with `$slugKeyName`.
#[model(table = "posts", hooks)]
pub struct PostWithScopeHelpers {
    pub id: i32,
    pub title: String,
    pub subtitle: Option<String>,
    pub slug: Option<String>,
    pub dummy: Option<String>,
}

impl Sluggable for PostWithScopeHelpers {
    fn sluggable() -> Vec<Slug<Self>> {
        vec![
            Slug::new(PostWithScopeHelpers::slug).source(PostWithScopeHelpers::title),
            Slug::new(PostWithScopeHelpers::dummy).source(PostWithScopeHelpers::subtitle),
        ]
    }
}

impl SluggableScopeHelpers for PostWithScopeHelpers {}

laravel_sluggable::sluggable_hooks!(PostWithScopeHelpers);
