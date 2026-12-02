//! Easy creation of slugs for your Laravel Rust models: a port of
//! [cviebrock/eloquent-sluggable](https://github.com/cviebrock/eloquent-sluggable).
//!
//! Slugs are made by a port of [cocur/slugify](https://github.com/cocur/slugify) with its own
//! transliteration rules, so they match the PHP package's. See the
//! [README](https://github.com/rivervo/laravel-sluggable) for the guide.

mod config;
mod error;
mod provider;
mod rules;
mod sluggable;
mod slugify;

pub use crate::config::{SlugMethod, SlugOptions, SluggableConfig, UniqueSuffix};
pub use crate::error::InvalidSlugAttribute;
pub use crate::provider::SluggableServiceProvider;
pub use crate::sluggable::{
    Slug, SlugColumn, SlugService, SlugSource, SlugSubject, Sluggable, SluggableScopeHelpers, SourceValue, creating,
    updating,
};
pub use crate::slugify::{Slugify, SlugifyOptions};
