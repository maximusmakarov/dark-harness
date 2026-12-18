//! Shared resolution of agent limits: explicit CLI flag, then `config.agent`,
//! then the command's built-in default.

use dshr_config::Config;

pub(crate) struct Limits {
    pub(crate) max_steps: usize,
    pub(crate) max_tokens: u32,
    pub(crate) compaction: dshr_compaction::CompactionConfig,
}

pub(crate) fn resolve(
    config: &Config,
    max_steps: Option<usize>,
    max_tokens: Option<u32>,
    default_steps: usize,
) -> Limits {
    Limits {
        max_steps: max_steps
            .or(config.agent.max_steps)
            .unwrap_or(default_steps)
            .max(1),
        max_tokens: max_tokens
            .or(config.agent.max_tokens)
            .unwrap_or(4096)
            .max(1),
        compaction: dshr_compaction::CompactionConfig {
            threshold_tokens: config.agent.compaction.threshold_tokens,
            keep_last_turns: config.agent.compaction.keep_last_turns,
            max_summary_tokens: config.agent.compaction.max_summary_tokens,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dshr_config::ConfigLoader;

    fn write(path: &std::path::Path, text: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("parent");
        }
        std::fs::write(path, text).expect("write");
    }

    #[test]
    fn resolve_uses_the_same_merged_layers_as_the_server() {
        let dir = tempfile::tempdir().expect("tempdir");
        write(
            &dir.path().join("bundles/base/config.yaml"),
            "agent:\n  max_steps: 9\n  max_tokens: 2048\n  compaction:\n    threshold_tokens: 60000\n    keep_last_turns: 4\n    max_summary_tokens: 512\ntools:\n  output_limit_chars: 15000\n",
        );
        write(
            &dir.path().join("profiles/work/profile.yaml"),
            "bundles: [base]\nagent:\n  max_steps: 12\n  max_tokens: 8192\n  compaction:\n    threshold_tokens: 50000\n    keep_last_turns: 3\n    max_summary_tokens: 2048\n",
        );
        write(
            &dir.path().join("config.yaml"),
            "version: 1\nagent:\n  max_tokens: 3000\n",
        );
        let loaded = ConfigLoader::new(dir.path(), "work")
            .load()
            .expect("merged config");
        let limits = resolve(&loaded.config, None, None, 16);
        assert_eq!(limits.max_steps, 12);
        assert_eq!(limits.max_tokens, 3000);
        assert_eq!(limits.compaction.threshold_tokens, 50_000);
        assert_eq!(limits.compaction.keep_last_turns, 3);
        assert_eq!(limits.compaction.max_summary_tokens, 2048);
        assert_eq!(loaded.config.tools.output_limit_chars, 15_000);

        let explicit = resolve(&loaded.config, Some(3), Some(500), 16);
        assert_eq!(explicit.max_steps, 3);
        assert_eq!(explicit.max_tokens, 500);
    }
}
