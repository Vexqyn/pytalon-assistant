//! The plugin host. The engine is the assistant; a plugin brings a field.
//!
//! Adding a field is two steps: write a module that implements `Plugin`, and
//! push it in `PluginHost::new`. Nothing in the core mentions Python.

pub mod python_fundamentals;

use crate::static_database::practice_specs::PracticeSpec;

/// One teachable topic a plugin offers.
#[derive(Clone, Copy)]
pub struct Topic {
    pub name: &'static str,
}

/// What a plugin provides: the topics it teaches, how to teach one, and the
/// practice task it owns.
pub trait Plugin: Send + Sync {
    fn topics(&self) -> &'static [Topic];

    /// Teach one topic (the plugin owns the whole lesson flow).
    fn teach(&self, topic: &str);

    /// The practice task for a topic, when the plugin has one.
    fn practice(&self, topic: &str) -> Option<&'static PracticeSpec>;
}

pub struct PluginHost {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginHost {
    pub fn new() -> Self {
        PluginHost {
            plugins: vec![Box::new(python_fundamentals::PythonFundamentals)],
        }
    }

    pub fn plugin_for(&self, topic: &str) -> Option<&dyn Plugin> {
        self.plugins
            .iter()
            .find(|plugin| plugin.topics().iter().any(|entry| entry.name == topic))
            .map(|plugin| plugin.as_ref())
    }

    pub fn teach(&self, topic: &str) {
        if let Some(plugin) = self.plugin_for(topic) {
            plugin.teach(topic);
        }
    }

    pub fn practice(&self, topic: &str) -> Option<&'static PracticeSpec> {
        self.plugin_for(topic)
            .and_then(|plugin| plugin.practice(topic))
    }
}

static HOST: std::sync::OnceLock<PluginHost> = std::sync::OnceLock::new();

pub fn host() -> &'static PluginHost {
    HOST.get_or_init(PluginHost::new)
}
