use unity_libs::core_module::{GameObject, RectTransform};
use unity_libs::math::Vector2;
use unity_libs::text_rendering_module::TextAnchor;
use unity_libs::ui::Image;

use super::primitives::{Label, Panel};
use super::theme::theme;

pub const TAB_HEIGHT: f32 = 20.0;
pub const TAB_MIN_WIDTH: f32 = 80.0;
pub const TAB_PADDING: f32 = 8.0;

#[derive(Clone)]
pub struct TabId(pub u32);

pub struct Tab {
    pub id: TabId,
    pub title: String,
    pub content: GameObject,
    pub tab_button: GameObject,
}

impl Tab {
    pub fn new(id: u32, title: &str, content: GameObject, tab_button: GameObject) -> Self {
        Self {
            id: TabId(id),
            title: title.to_string(),
            content,
            tab_button,
        }
    }

    pub fn set_active(&self, active: bool) {
        self.content.set_active(active);
        let t = theme();
        if let Some(img) = self.tab_button.get::<Image>() {
            img.as_graphic().set_color(if active { t.tab_active } else { t.tab_inactive });
        }
    }
}

pub struct TabBar {
    pub root: GameObject,
    tabs: Vec<Tab>,
    active_index: usize,
    next_id: u32,
}

impl TabBar {
    pub fn new(parent: &GameObject) -> Option<Self> {
        let t = theme();
        let root = Panel::builder()
            .name("TabBar")
            .color(t.toolbar)
            .build()
            .create(Some(parent))?;

        if let Some(rect) = root.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 1.0 });
            rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
            rect.set_pivot(Vector2 { x: 0.5, y: 1.0 });
            rect.set_size_delta(Vector2 { x: 0.0, y: TAB_HEIGHT });
            rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
        }

        Some(Self {
            root,
            tabs: Vec::new(),
            active_index: 0,
            next_id: 0,
        })
    }

    pub fn add_tab(&mut self, title: &str, content_parent: &GameObject) -> Option<TabId> {
        let t = theme();
        let id = self.next_id;
        self.next_id += 1;

        let tab_btn = Panel::builder()
            .name(format!("Tab_{}", id))
            .color(if self.tabs.is_empty() { t.tab_active } else { t.tab_inactive })
            .build()
            .create(Some(&self.root))?;

        if let Some(rect) = tab_btn.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_anchor_max(Vector2 { x: 0.0, y: 1.0 });
            rect.set_pivot(Vector2 { x: 0.0, y: 0.5 });
            let x_offset = self.tabs.len() as f32 * TAB_MIN_WIDTH;
            rect.set_anchored_position(Vector2 { x: x_offset, y: 0.0 });
            rect.set_size_delta(Vector2 { x: TAB_MIN_WIDTH, y: 0.0 });
        }

        Label::builder()
            .name("TabLabel")
            .text(title.to_string())
            .font_size(11)
            .alignment(TextAnchor::MiddleCenter)
            .stretch(true)
            .padding((TAB_PADDING, 0.0, TAB_PADDING, 0.0))
            .build()
            .create(Some(&tab_btn));

        let content = Panel::builder()
            .name(format!("Content_{}", id))
            .color(t.panel)
            .build()
            .create(Some(content_parent))?;

        if let Some(rect) = content.get::<RectTransform>() {
            rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
            rect.set_offset_min(Vector2 { x: 0.0, y: 0.0 });
            rect.set_offset_max(Vector2 { x: 0.0, y: 0.0 });
        }

        let is_first = self.tabs.is_empty();
        content.set_active(is_first);

        let tab = Tab::new(id, title, content, tab_btn);
        let tab_id = tab.id.clone();
        self.tabs.push(tab);

        Some(tab_id)
    }

    pub fn set_active(&mut self, id: &TabId) {
        for (i, tab) in self.tabs.iter().enumerate() {
            let active = tab.id.0 == id.0;
            tab.set_active(active);
            if active {
                self.active_index = i;
            }
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active_index)
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }
}
