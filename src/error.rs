//! The package's error.

/// `SlugService::create_slug` was given an attribute that isn't one of the model's slugs, and no
/// settings: PHP's `InvalidArgumentException`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "Argument 2 passed to SlugService::createSlug ['{attribute}'] is not a valid slug attribute for model {model}."
)]
pub struct InvalidSlugAttribute {
    /// The attribute that was given.
    pub attribute: String,
    /// The model's name.
    pub model: &'static str,
}
