use std::path::Path;

use dshr_config::Config;
use dshr_sandbox::SandboxMode;
use dshr_tools::ToolRegistry;

/// Enabled plugin specs for the current workspace, in config order.
pub fn specs(config: &Config) -> Vec<dshr_cordis::CordisPluginSpec> {
    let Ok(root) = std::env::current_dir() else {
        return Vec::new();
    };
    config
        .plugins
        .cordis
        .iter()
        .filter(|plugin| plugin.enabled)
        .map(|plugin| {
            let mut env = plugin.env.clone();
            if plugin.allow_native_addons {
                env.insert("DSHR_ALLOW_NATIVE_ADDONS".into(), "1".into());
            }
            dshr_cordis::CordisPluginSpec {
                name: plugin.name.clone(),
                entry: plugin.entry.clone(),
                root: root.clone(),
                env,
                grants: plugin.grants.clone(),
                sandbox: match plugin.sandbox.mode {
                    SandboxMode::DangerFull => dshr_cordis::CordisSandbox::Unconfined,
                    mode => dshr_cordis::CordisSandbox::Confined {
                        mode,
                        network: plugin.sandbox.network,
                        read_scope: config.sandbox.read_scope,
                        denied_read_paths: config.sandbox.deny_read.clone(),
                        denied_read_names: config.sandbox.deny_names.clone(),
                        allow_read_roots: config.sandbox.allow_read.clone(),
                    },
                },
                startup_timeout_secs: plugin.sandbox.startup_timeout_secs,
            }
        })
        .collect()
}

/// Connects configured Cordis/npm plugins through their node sidecars.
///
/// One-shot commands (run, TUI, ACP, prompt, schedule) mount plugins once; the
/// HTTP server uses [`dshr_cordis::CordisManager`] instead so plugins can be
/// reloaded while it runs.
pub async fn register(registry: &ToolRegistry, config: &Config, home: &Path) {
    if crate::runtime_flags::safe_mode() {
        tracing::warn!("safe mode: skipping Cordis plugins");
        return;
    }
    for spec in specs(config) {
        let name = spec.name.clone();
        match dshr_cordis::connect(spec, home).await {
            Ok(connection) => {
                // The connection is dropped here, but the tools keep the
                // backend alive for as long as they are registered.
                registry.register_all(connection.tools);
            }
            Err(error) => {
                tracing::warn!(plugin = %name, %error, "cordis plugin skipped");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dshr_config::ConfigLoader;

    #[test]
    fn configured_startup_timeout_reaches_the_cordis_spec() {
        let dir = tempfile::tempdir().expect("tempdir");
        let write_config = |text: &str| {
            std::fs::write(dir.path().join("config.yaml"), text).expect("config");
            ConfigLoader::new(dir.path(), "default")
                .with_patches(Vec::new())
                .load()
                .expect("load")
        };

        let default_loaded =
            write_config("plugins:\n  cordis:\n    - name: probe\n      entry: plugin.mjs\n");
        let default_specs = specs(&default_loaded.config);
        assert_eq!(default_specs.len(), 1);
        assert_eq!(
            default_specs[0].startup_timeout_secs, 30,
            "the product default must reach the Cordis spec"
        );

        let loaded = write_config(
            "plugins:\n  cordis:\n    - name: probe\n      entry: plugin.mjs\n      sandbox:\n        startup_timeout_secs: 47\n",
        );
        let configured = specs(&loaded.config);
        assert_eq!(configured.len(), 1);
        assert_eq!(configured[0].name, "probe");
        assert_eq!(
            configured[0].startup_timeout_secs, 47,
            "plugins.cordis[].sandbox.startup_timeout_secs must reach CordisPluginSpec/manager"
        );
    }
}
