use signal::Following;

use crate::{Configuration, ConfigurationChange, ConfigurationReadout, HookConfiguration, Set};

impl Following for Configuration {
    type Change = Set;

    fn after(mut state: Self, change: Self::Change) -> Self {
        match change {
            Set::TextBudget(value) => state.text_budget_option = Some(value),
            Set::FlowsRoot(value) => state.flows_root_option = Some(value),
            Set::IdentityProducer(value) => state.identity_producer_option = Some(value),
            Set::SessionsDirectories(value) => state.sessions_directories_option = Some(value),
            Set::ThreadDatabases(value) => state.thread_databases_option = Some(value),
            Set::SubscriberCapacity(value) => state.subscriber_capacity_option = Some(value),
            // The hook settings are the hook configuration's.
            Set::Hooks(_)
            | Set::RemoveHook(_)
            | Set::HookClient(_)
            | Set::CodexHomes(_)
            | Set::CodexExecutable(_) => {}
        }
        state
    }
}

/// The hooks to install, and where and with what they are installed; every
/// other setting is the configuration's.
impl Following for HookConfiguration {
    type Change = Set;

    fn after(mut state: Self, change: Self::Change) -> Self {
        match change {
            Set::Hooks(hooks) => state.hooks = hooks,
            Set::RemoveHook(name) => state.hooks.0.retain(|held| *held != name),
            Set::HookClient(value) => state.hook_client_option = Some(value),
            Set::CodexHomes(value) => state.codex_homes_option = Some(value),
            Set::CodexExecutable(value) => state.codex_executable_option = Some(value),
            Set::TextBudget(_)
            | Set::FlowsRoot(_)
            | Set::IdentityProducer(_)
            | Set::SessionsDirectories(_)
            | Set::ThreadDatabases(_)
            | Set::SubscriberCapacity(_) => {}
        }
        state
    }
}

/// The readout follows each value set, each change in which of the recorded
/// sessions directories are still awaited, and each installation of the
/// hooks.
impl Following for ConfigurationReadout {
    type Change = ConfigurationChange;

    fn after(mut state: Self, change: Self::Change) -> Self {
        match change {
            ConfigurationChange::Set(set) => {
                state.configuration = Configuration::after(state.configuration, set.clone());
                state.hook_configuration = HookConfiguration::after(state.hook_configuration, set);
            }
            ConfigurationChange::AwaitedDirectories(awaited) => {
                state.awaited_directories = awaited;
            }
            ConfigurationChange::Installations(installations) => {
                state.installations = installations;
            }
        }
        state
    }
}
