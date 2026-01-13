use unity_libs::core_module::{GameObject, Object, RectTransform, Screen};
use unity_libs::input_legacy_module::Input;
use unity_libs::math::Vector2;

use super::drag::{self, start_window_drag};
use super::primitives::Panel;
use super::tab::{Tab, TabBar, TAB_HEIGHT};
use super::theme::theme;

#[derive(Clone, Copy, PartialEq)]
pub enum DockSide {
    None,
    Left,
    Right,
}

pub struct FloatingWindow {
    pub id: u32,
    pub root: GameObject,
    pub tab_bar: TabBar,
    pub content_area: GameObject,
    pub dock_side: DockSide,
}

impl FloatingWindow {
    pub fn new(id: u32, parent: &GameObject, title: &str, size: (f32, f32), position: (f32, f32)) -> Option<Self> {
        let t = theme();

        let root = Panel::builder()
            .name(format!("Window_{}", id))
            .size(size)
            .position(position)
            .color(t.background)
            .build()
            .create(Some(parent))?;

        let content_area = Panel::builder()
            .name("ContentArea")
            .color(t.panel)
            .build()
            .create(Some(&root))?;

        if let Some(rect) = content_area.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_min(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_max(Vector2 { x: -1.0, y: -TAB_HEIGHT });
        }

        let mut tab_bar = TabBar::new(&root)?;
        tab_bar.add_tab(title, &content_area)?;

        Some(Self { id, root, tab_bar, content_area, dock_side: DockSide::None })
    }

    pub fn new_docked(id: u32, parent: &GameObject, title: &str, side: DockSide, width: f32) -> Option<Self> {
        let t = theme();

        let root = Panel::builder()
            .name(format!("Window_{}", id))
            .color(t.background)
            .build()
            .create(Some(parent))?;

        if let Some(rect) = root.get::<RectTransform>() {
            match side {
                DockSide::Left => {
                    rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
                    rect.set_anchor_max(Vector2 { x: 0.0, y: 1.0 });
                    rect.set_pivot(Vector2 { x: 0.0, y: 0.5 });
                    rect.set_size_delta(Vector2 { x: width, y: 0.0 });
                    rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
                }
                DockSide::Right => {
                    rect.set_anchor_min(Vector2 { x: 1.0, y: 0.0 });
                    rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
                    rect.set_pivot(Vector2 { x: 1.0, y: 0.5 });
                    rect.set_size_delta(Vector2 { x: width, y: 0.0 });
                    rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
                }
                DockSide::None => {}
            }
        }

        let content_area = Panel::builder()
            .name("ContentArea")
            .color(t.panel)
            .build()
            .create(Some(&root))?;

        if let Some(rect) = content_area.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_min(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_max(Vector2 { x: -1.0, y: -TAB_HEIGHT });
        }

        let mut tab_bar = TabBar::new(&root)?;
        tab_bar.add_tab(title, &content_area)?;

        Some(Self { id, root, tab_bar, content_area, dock_side: side })
    }

    pub fn add_tab(&mut self, title: &str) -> Option<&Tab> {
        let id = self.tab_bar.add_tab(title, &self.content_area)?;
        self.tab_bar.set_active(&id);
        self.tab_bar.active_tab()
    }

    pub fn set_active(&self, active: bool) {
        self.root.set_active(active);
    }

    pub fn destroy(self) {
        Object::destroy_immediate(Some(self.root.as_object()), false);
    }

    pub fn update(&mut self) {
        let mouse = Input::get_mouse_position();
        let mouse2 = Vector2 { x: mouse.x, y: mouse.y };
        let Some(rect) = self.root.get::<RectTransform>() else { return };

        if Input::get_mouse_button_down(0) && !drag::is_dragging() {
            if self.is_mouse_in_tab_bar(mouse2) {
                let pos = rect.get_anchored_position();
                let size = rect.get_size_delta();
                let cx = Screen::get_width() as f32 / 2.0;
                let cy = Screen::get_height() as f32 / 2.0;
                let wx = cx + pos.x;
                let wy = cy + pos.y;

                let offset = Vector2 { x: mouse.x - wx, y: mouse.y - wy };
                start_window_drag(self.id, mouse2, offset);
            }
        }

        if drag::is_dragging_window() && drag::dragging_window_id() == Some(self.id) {
            if Input::get_mouse_button(0) {
                let off = drag::drag_offset();
                let cx = Screen::get_width() as f32 / 2.0;
                let cy = Screen::get_height() as f32 / 2.0;
                rect.set_anchored_position(Vector2 {
                    x: mouse.x - off.x - cx,
                    y: mouse.y - off.y - cy,
                });
            }

            if Input::get_mouse_button_up(0) {
                drag::end_drag();
            }
        }
    }

    fn is_mouse_in_tab_bar(&self, mouse: Vector2) -> bool {
        let Some(rect) = self.root.get::<RectTransform>() else { return false };
        let pos = rect.get_anchored_position();
        let size = rect.get_size_delta();
        let cx = Screen::get_width() as f32 / 2.0;
        let cy = Screen::get_height() as f32 / 2.0;
        let wx = cx + pos.x;
        let wy = cy + pos.y;

        mouse.x >= wx - size.x / 2.0
            && mouse.x <= wx + size.x / 2.0
            && mouse.y >= wy + size.y / 2.0 - TAB_HEIGHT
            && mouse.y <= wy + size.y / 2.0
    }

    pub fn get_rect(&self) -> Option<RectTransform> {
        self.root.get::<RectTransform>()
    }

    pub fn active_content(&self) -> Option<&GameObject> {
        self.tab_bar.active_tab().map(|t| &t.content)
    }
}
