pub mod builder;
pub mod hierarchy;
pub mod inspector;

use il2cpp_resolver::StaticBool;
use tracing::info;
use unity_libs::core_module::KeyCode;
use unity_libs::input_legacy_module::Input;

pub use builder::{FloatingWindow, next_window_id, root};

static UI_VISIBLE: StaticBool = StaticBool::new(false);

pub fn init() {
    if !builder::init() {
        return;
    }

    hierarchy::create();
    inspector::create();

    info!("UI ready, press F6 to toggle");
}

pub fn update() {
    if Input::get_key_down(KeyCode::F6) {
        toggle();
    }

    if UI_VISIBLE.get() {
        hierarchy::update();
        inspector::update();
    }
}

pub fn shutdown() {
    hierarchy::shutdown();
    inspector::shutdown();
    builder::shutdown();
}

fn toggle() {
    let visible = UI_VISIBLE.toggle();
    hierarchy::set_visible(visible);
    inspector::set_visible(visible);
}
