use unity_libs::core_module::{GameObject, Object, RectTransform, Screen, Transform};
use unity_libs::input_legacy_module::Input;
use unity_libs::math::Vector2;
use unity_libs::ui_module::RectTransformUtility;

use super::drag::{self, start_tab_drag, start_window_drag};
use super::primitives::Panel;
use super::tab::{TAB_HEIGHT, Tab, TabBar, TabId};
use super::theme::theme;

const DEFAULT_FLOATING_SIZE: (f32, f32) = (300.0, 400.0);

#[derive(Clone, Copy, PartialEq)]
pub enum DockSide {
    None,
    Left,
    Right
}

pub struct FloatingWindow {
    pub id: u32,
    pub root: GameObject,
    pub tab_bar: TabBar,
    pub body: GameObject,
    pub dock_side: DockSide,
    dragging_tab: Option<TabId>,
    drag_offset: Vector2
}

impl FloatingWindow {
    pub fn new(
        id: u32,
        parent: &GameObject,
        title: &str,
        size: (f32, f32),
        position: (f32, f32)
    ) -> Option<Self> {
        let t = theme();

        let root = Panel::builder()
            .name(format!("Window_{}", id))
            .size(size)
            .position(position)
            .color(t.background)
            .build()
            .create(Some(parent))?;

        let body = Panel::builder().name("Body").color(t.panel).build().create(Some(&root))?;

        if let Some(rect) = body.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_min(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_max(Vector2 { x: -1.0, y: -TAB_HEIGHT });
        }

        let mut tab_bar = TabBar::new(&root)?;
        tab_bar.add_tab(title, &body)?;

        Some(Self {
            id,
            root,
            tab_bar,
            body,
            dock_side: DockSide::None,
            dragging_tab: None,
            drag_offset: Vector2::ZERO
        })
    }

    pub fn new_docked(
        id: u32,
        parent: &GameObject,
        title: &str,
        side: DockSide,
        width: f32
    ) -> Option<Self> {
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

        let body = Panel::builder().name("Body").color(t.panel).build().create(Some(&root))?;

        if let Some(rect) = body.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_min(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_max(Vector2 { x: -1.0, y: -TAB_HEIGHT });
        }

        let mut tab_bar = TabBar::new(&root)?;
        tab_bar.add_tab(title, &body)?;

        Some(Self {
            id,
            root,
            tab_bar,
            body,
            dock_side: side,
            dragging_tab: None,
            drag_offset: Vector2::ZERO
        })
    }

    pub fn add_tab(&mut self, title: &str) -> Option<&Tab> {
        let id = self.tab_bar.add_tab(title, &self.body)?;
        self.tab_bar.set_active(&id);
        self.tab_bar.active_tab()
    }

    pub fn set_active(&self, active: bool) { self.root.set_active(active); }

    pub fn destroy(self) { Object::destroy_immediate(Some(self.root.as_object()), false); }

    pub fn update(&mut self) -> Option<TearOffRequest> {
        let mouse = Input::get_mouse_position();
        let mouse2 = Vector2 { x: mouse.x, y: mouse.y };

        if Input::get_mouse_button_down(0)
            && !drag::is_dragging()
            && let Some(tab) = self.tab_bar.active_tab()
            && let Some(ref rect) = tab.tab_button.get::<RectTransform>()
            && RectTransformUtility::rectangle_contains_screen_point(Some(rect.clone()), mouse2)
        {
            self.bring_to_front();
            if self.dock_side == DockSide::None {
                start_window_drag(self.id, mouse2, self.calc_window_offset(mouse2));
            } else {
                self.drag_offset = self.calc_tab_offset(rect, mouse2);
                self.dragging_tab = Some(tab.id.clone());
                start_tab_drag(&tab.id, mouse2);
            }
            return None;
        }

        if Input::get_mouse_button_down(0)
            && !drag::is_dragging()
            && self.dock_side == DockSide::None
            && let Some(bar_rect) = self.tab_bar.root.get::<RectTransform>()
            && RectTransformUtility::rectangle_contains_screen_point(Some(bar_rect), mouse2)
        {
            self.bring_to_front();
            start_window_drag(self.id, mouse2, self.calc_window_offset(mouse2));
        }

        if self.dragging_tab.is_some()
            && Input::get_mouse_button(0)
            && drag::threshold_met()
            && let Some(bar_rect) = self.tab_bar.root.get::<RectTransform>()
            && !RectTransformUtility::rectangle_contains_screen_point(Some(bar_rect), mouse2)
        {
            let tab_id = self.dragging_tab.take();
            let offset = self.drag_offset;
            drag::end_drag();
            if let Some(id) = tab_id {
                return Some(TearOffRequest {
                    source_window_id: self.id,
                    tab_id: id,
                    mouse_pos: mouse2,
                    cursor_offset: offset
                });
            }
        }

        if self.dragging_tab.is_some() && Input::get_mouse_button_up(0) {
            self.dragging_tab = None;
            drag::end_drag();
        }

        if self.dock_side == DockSide::None {
            self.update_floating_drag(mouse2);
        }

        None
    }

    fn calc_tab_offset(&self, tab_rect: &RectTransform, mouse: Vector2) -> Vector2 {
        let mut local = Vector2::ZERO;
        RectTransformUtility::screen_point_to_local_point_in_rectangle(
            Some(tab_rect.clone()),
            mouse,
            None,
            &mut local
        );
        local
    }

    fn calc_window_offset(&self, mouse: Vector2) -> Vector2 {
        if let Some(rect) = self.root.get::<RectTransform>() {
            let pos = rect.get_anchored_position();
            let cx = Screen::get_width() as f32 / 2.0;
            let cy = Screen::get_height() as f32 / 2.0;
            let wx = cx + pos.x;
            let wy = cy + pos.y;
            Vector2 {
                x: mouse.x - wx,
                y: mouse.y - wy
            }
        } else {
            Vector2::ZERO
        }
    }

    fn update_floating_drag(&mut self, mouse: Vector2) {
        if drag::is_dragging_window()
            && drag::dragging_window_id() == Some(self.id)
            && let Some(rect) = self.root.get::<RectTransform>()
        {
            if Input::get_mouse_button(0) {
                let off = drag::drag_offset();
                let cx = Screen::get_width() as f32 / 2.0;
                let cy = Screen::get_height() as f32 / 2.0;
                rect.set_anchored_position(Vector2 {
                    x: mouse.x - off.x - cx,
                    y: mouse.y - off.y - cy
                });
            }
            if Input::get_mouse_button_up(0) {
                drag::end_drag();
            }
        }
    }

    pub fn get_rect(&self) -> Option<RectTransform> { self.root.get::<RectTransform>() }

    pub fn active_content(&self) -> Option<&GameObject> {
        self.tab_bar.active_tab().map(|t| &t.content)
    }

    pub fn bring_to_front(&self) {
        if let Some(transform) = self.root.get_transform() {
            transform.set_as_last_sibling();
        }
    }

    pub fn undock(&mut self, mouse_pos: Vector2, cursor_offset: Vector2) {
        if self.dock_side == DockSide::None {
            return;
        }

        self.dock_side = DockSide::None;
        if let Some(rect) = self.root.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.5, y: 0.5 });
            rect.set_anchor_max(Vector2 { x: 0.5, y: 0.5 });
            rect.set_pivot(Vector2 { x: 0.0, y: 1.0 });
            rect.set_size_delta(Vector2 {
                x: DEFAULT_FLOATING_SIZE.0,
                y: DEFAULT_FLOATING_SIZE.1
            });

            let cx = Screen::get_width() as f32 / 2.0;
            let cy = Screen::get_height() as f32 / 2.0;

            rect.set_anchored_position(Vector2 {
                x: mouse_pos.x - cx - cursor_offset.x,
                y: mouse_pos.y - cy - cursor_offset.y
            });

            start_window_drag(self.id, mouse_pos, cursor_offset);
        }
    }
}

pub struct TearOffRequest {
    pub source_window_id: u32,
    pub tab_id: TabId,
    pub mouse_pos: Vector2,
    pub cursor_offset: Vector2
}
