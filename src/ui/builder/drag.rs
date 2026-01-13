use il2cpp_resolver::{Static, StaticBool};
use unity_libs::core_module::{Color, GameObject, RectTransform};
use unity_libs::input_legacy_module::Input;
use unity_libs::math::Vector2;

use super::primitives::Panel;
use super::tab::TabId;
use super::theme::theme;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DockZone {
    #[default]
    None,
    Center,
    Left,
    Right,
    Top,
    Bottom
}

#[derive(Clone, Copy, Default)]
pub struct DragState {
    pub is_dragging: bool,
    pub drag_start: Vector2,
    pub drag_offset: Vector2
}

static DRAG_STATE: Static<DragState> = Static::new(DragState {
    is_dragging: false,
    drag_start: Vector2 { x: 0.0, y: 0.0 },
    drag_offset: Vector2 { x: 0.0, y: 0.0 }
});

static DRAGGING_TAB: Static<Option<u32>> = Static::new(None);
static DRAGGING_WINDOW: Static<Option<u32>> = Static::new(None);
const DRAG_THRESHOLD: f32 = 5.0;
static THRESHOLD_MET: StaticBool = StaticBool::new(false);

pub fn start_tab_drag(tab_id: &TabId, mouse_pos: Vector2) {
    DRAGGING_TAB.set(Some(tab_id.0));
    DRAG_STATE.set(DragState {
        is_dragging: true,
        drag_start: mouse_pos,
        drag_offset: Vector2 { x: 0.0, y: 0.0 }
    });
    THRESHOLD_MET.set(false);
}

pub fn start_window_drag(window_id: u32, mouse_pos: Vector2, offset: Vector2) {
    DRAGGING_WINDOW.set(Some(window_id));
    DRAG_STATE.set(DragState {
        is_dragging: true,
        drag_start: mouse_pos,
        drag_offset: offset
    });
    THRESHOLD_MET.set(true);
}

pub fn end_drag() {
    DRAGGING_TAB.set(None);
    DRAGGING_WINDOW.set(None);
    DRAG_STATE.set(DragState::default());
    THRESHOLD_MET.set(false);
}

pub fn is_dragging() -> bool { DRAG_STATE.get().is_dragging }

pub fn is_dragging_window() -> bool { DRAGGING_WINDOW.get().is_some() }

pub fn dragging_window_id() -> Option<u32> { DRAGGING_WINDOW.get() }

pub fn drag_offset() -> Vector2 { DRAG_STATE.get().drag_offset }

pub fn threshold_met() -> bool {
    if THRESHOLD_MET.get() {
        return true;
    }
    let state = DRAG_STATE.get();
    let mouse = Input::get_mouse_position();
    let dist =
        ((mouse.x - state.drag_start.x).powi(2) + (mouse.y - state.drag_start.y).powi(2)).sqrt();
    if dist > DRAG_THRESHOLD {
        THRESHOLD_MET.set(true);
        true
    } else {
        false
    }
}

pub struct DragPreview {
    pub root: GameObject
}

impl DragPreview {
    pub fn new(parent: &GameObject, width: f32, height: f32) -> Option<Self> {
        let t = theme();
        let root = Panel::builder()
            .name("DragPreview")
            .size((width, height))
            .color(Color {
                r: t.background.r,
                g: t.background.g,
                b: t.background.b,
                a: 0.7
            })
            .build()
            .create(Some(parent))?;

        root.set_active(false);
        Some(Self { root })
    }

    pub fn show(&self, x: f32, y: f32) {
        self.root.set_active(true);
        if let Some(rect) = self.root.get::<RectTransform>() {
            rect.set_anchored_position(Vector2 { x, y });
        }
    }

    pub fn hide(&self) { self.root.set_active(false); }
}

pub struct DropZoneHighlight {
    pub root: GameObject
}

impl DropZoneHighlight {
    pub fn new(parent: &GameObject) -> Option<Self> {
        let t = theme();
        let root = Panel::builder()
            .name("DropHighlight")
            .color(t.drop_highlight)
            .build()
            .create(Some(parent))?;

        root.set_active(false);
        Some(Self { root })
    }

    pub fn show(&self, zone: DockZone, parent_rect: &RectTransform) {
        self.root.set_active(true);
        let Some(rect) = self.root.get::<RectTransform>() else { return };

        let size = parent_rect.get_size_delta();
        match zone {
            DockZone::None => self.root.set_active(false),
            DockZone::Center => {
                rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
                rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
                rect.set_offset_min(Vector2 { x: 0.0, y: 0.0 });
                rect.set_offset_max(Vector2 { x: 0.0, y: 0.0 });
            }
            DockZone::Left => {
                rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
                rect.set_anchor_max(Vector2 { x: 0.0, y: 1.0 });
                rect.set_pivot(Vector2 { x: 0.0, y: 0.5 });
                rect.set_size_delta(Vector2 { x: size.x * 0.5, y: 0.0 });
                rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
            }
            DockZone::Right => {
                rect.set_anchor_min(Vector2 { x: 1.0, y: 0.0 });
                rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
                rect.set_pivot(Vector2 { x: 1.0, y: 0.5 });
                rect.set_size_delta(Vector2 { x: size.x * 0.5, y: 0.0 });
                rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
            }
            DockZone::Top => {
                rect.set_anchor_min(Vector2 { x: 0.0, y: 1.0 });
                rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
                rect.set_pivot(Vector2 { x: 0.5, y: 1.0 });
                rect.set_size_delta(Vector2 { x: 0.0, y: size.y * 0.5 });
                rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
            }
            DockZone::Bottom => {
                rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
                rect.set_anchor_max(Vector2 { x: 1.0, y: 0.0 });
                rect.set_pivot(Vector2 { x: 0.5, y: 0.0 });
                rect.set_size_delta(Vector2 { x: 0.0, y: size.y * 0.5 });
                rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
            }
        }
    }

    pub fn hide(&self) { self.root.set_active(false); }
}
