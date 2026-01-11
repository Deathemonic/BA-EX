use il2cpp_resolver::Il2CppRuntime;
use il2cpp_resolver::memory::scan_unity_player;
use tracing::{error, info};
use unity_libs::runtime::RuntimeBuilder;

use super::hooks::Hooks;
use super::runtime::Explorer;

const UPDATE_PATTERNS: &[&str] = &[
    "48 89 5c 24 ? 57 48 83 ec ? 48 8b 41 ? 8b fa 48 8b d9 48 85 c0 74 ? 80 78",
    "48 89 5c 24 ? 57 48 83 ec ? 48 8b 81 ? ? ? ? 8b fa 48 8b d9 48 85 c0 74 ? 80 78",
    "48 89 5c 24 ? 56 48 83 ec ? 48 8b 81 ? ? ? ? 8b f2",
    "48 89 74 24 ? 57 48 83 ec ? 8b f2 48 8b f9 e8 ? ? ? ? 84 c0",
    "48 89 5c 24 ? 56 48 83 ec ? 8b f2 48 8b d9 e8 ? ? ? ? 84 c0 0f 85"
];

pub fn run() {
    tracing_subscriber::fmt::init();

    let Some(runtime) = Il2CppRuntime::wait_and_init(30) else {
        error!("IL2CPP init timeout");
        return;
    };

    info!("IL2CPP ready, {} assemblies", runtime.assemblies().len());

    let Some(update_target) = UPDATE_PATTERNS.iter().find_map(|p| scan_unity_player(p)) else {
        error!("Update method not found");
        return;
    };

    info!("Update found at {:?}", update_target);

    if let Err(e) = RuntimeBuilder::new(Explorer::new())
        .with_hook_provider(Hooks::new())
        .with_update_target(update_target)
        .run()
    {
        error!("Runtime failed: {}", e);
    }
}

pub fn shutdown() { unity_libs::runtime::shutdown(); }
