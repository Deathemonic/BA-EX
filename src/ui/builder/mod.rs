pub mod dock;
pub mod drag;
pub mod primitives;
pub mod tab;
pub mod theme;
pub mod window;

use il2cpp_resolver::{Handle, Static};
use unity_libs::core_module::{GameObject, Object};
use unity_libs::math::Vector2;
use unity_libs::ui::canvas_scaler::{ScaleMode, ScreenMatchMode};
use unity_libs::ui::{CanvasScaler, GraphicRaycaster};
use unity_libs::ui_module::{Canvas, RenderMode};

pub use dock::DockArea;
pub use drag::DockZone;
pub use primitives::{Anchor, Label, Panel};
pub use tab::{Tab, TabBar, TabId};
pub use theme::{set_theme, theme, Theme};
pub use window::{DockSide, FloatingWindow};

static ROOT: Handle<GameObject> = Handle::new();
static NEXT_WINDOW_ID: Static<u32> = Static::new(0);

pub fn init() -> bool {
    let canvas_go = match GameObject::new_1("BAEXRoot") {
        Some(go) => go,
        None => return false,
    };

    Object::dont_destroy_on_load(Some(canvas_go.as_object()));

    let Some(canvas) = canvas_go.add::<Canvas>() else { return false };
    canvas.set_render_mode(RenderMode::ScreenSpaceOverlay);
    canvas.set_sorting_order(9999);

    if let Some(scaler) = canvas_go.add::<CanvasScaler>() {
        scaler.set_ui_scale_mode(ScaleMode::ConstantPixelSize);
        scaler.set_scale_factor(1.0);
    }

    canvas_go.add::<GraphicRaycaster>();

    ROOT.set(canvas_go);
    true
}

pub fn shutdown() {
    if let Some(root) = ROOT.take() {
        Object::destroy_immediate(Some(root.as_object()), false);
    }
}

pub fn root() -> Option<GameObject> {
    ROOT.get()
}

pub fn next_window_id() -> u32 {
    let id = NEXT_WINDOW_ID.get();
    NEXT_WINDOW_ID.set(id + 1);
    id
}
