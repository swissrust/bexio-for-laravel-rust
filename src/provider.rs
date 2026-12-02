use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::client::Bexio;
use crate::config::BexioConfig;

/// Registers the package's configuration, and with `BEXIO_TOKEN` set, the connection that
/// [`crate::client`] returns.
///
/// ```no_run
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(bexio::BexioServiceProvider);
/// });
/// ```
pub struct BexioServiceProvider;

impl ServiceProvider for BexioServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        mcp::skill("bexio", include_str!("../skills/bexio/SKILL.md"));

        let config = app.config().section::<BexioConfig>().clone();
        if config.mcp {
            crate::tools::register();
        }

        if let Some(token) = config
            .token
            .clone()
            .filter(|token| !token.trim().is_empty())
        {
            app.instance(Bexio::configured(token, &config));
        }
    }
}
