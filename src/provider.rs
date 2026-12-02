//! The service provider: PHP's `ServiceProvider`, which merges `config/sluggable.php`.

use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;

/// Registers the [`SluggableConfig`](crate::SluggableConfig) section:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_sluggable::SluggableServiceProvider);
///     })
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SluggableServiceProvider;

impl ServiceProvider for SluggableServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
