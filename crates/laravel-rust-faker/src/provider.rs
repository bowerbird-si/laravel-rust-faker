//! Laravel for Rust service provider registering [`FakerConfig`] and [`FakerHub`].

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::{FakerConfig, FakerHub};

/// Registers the `faker` configuration section and shared [`FakerHub`] singleton.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_faker::FakerServiceProvider;
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(FakerServiceProvider::new());
/// });
/// ```
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct FakerServiceProvider;

impl FakerServiceProvider {
    /// Creates the service provider.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ServiceProvider for FakerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move {
            let config = app.config().section::<FakerConfig>().clone();
            FakerHub::new(config).map_err(|error| laravel::abort_with(500, error.to_string()))
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let config = app.config().section::<FakerConfig>();
        config
            .validate()
            .map_err(|error| laravel::abort_with(500, error.to_string()))?;
        app.resolve::<FakerHub>().await?;
        Ok(())
    }
}
