use unity_libs::core_module::{GameObject, RectTransform};
use unity_libs::math::Vector2;

use super::drag::DockZone;
use super::primitives::Panel;
use super::tab::{TabBar, TAB_HEIGHT};
use super::theme::theme;

#[derive(Clone, Copy)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

pub struct DockArea {
    pub root: GameObject,
    pub tab_bar: TabBar,
    pub content_area: GameObject,
}

impl DockArea {
    pub fn new(parent: &GameObject) -> Option<Self> {
        let t = theme();

        let root = Panel::builder()
            .name("DockArea")
            .color(t.background)
            .build()
            .create(Some(parent))?;

        if let Some(rect) = root.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_offset_max(Vector2 { x: 0.0, y: 0.0 });
        }

        let content_area = Panel::builder()
            .name("DockContent")
            .color(t.panel)
            .build()
            .create(Some(&root))?;

        if let Some(rect) = content_area.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_offset_max(Vector2 { x: 0.0, y: -TAB_HEIGHT });
        }

        let tab_bar = TabBar::new(&root)?;

        Some(Self {
            root,
            tab_bar,
            content_area,
        })
    }

    pub fn add_tab(&mut self, title: &str) -> Option<GameObject> {
        let id = self.tab_bar.add_tab(title, &self.content_area)?;
        self.tab_bar.set_active(&id);
        self.tab_bar.active_tab().map(|t| t.content.clone())
    }

    pub fn dock(&mut self, zone: DockZone, title: &str) -> Option<GameObject> {
        match zone {
            DockZone::Center | DockZone::None => self.add_tab(title),
            _ => None,
        }
    }

    pub fn get_rect(&self) -> Option<RectTransform> {
        self.root.get::<RectTransform>()
    }
}
