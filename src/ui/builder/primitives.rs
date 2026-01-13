use bon::Builder;
use unity_libs::core_module::{Color, GameObject, RectTransform};
use unity_libs::math::Vector2;
use unity_libs::text_rendering_module::TextAnchor;
use unity_libs::ui::{Image, Text};

use super::theme::theme;
use crate::features::assetbundle;

#[derive(Clone, Copy, Default)]
pub enum Anchor {
    #[default]
    Center,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Top,
    Bottom,
    Left,
    Right,
    Stretch,
}

impl Anchor {
    pub fn apply(&self, rect: &RectTransform) {
        let (min, max, pivot) = match self {
            Anchor::Center => ((0.5, 0.5), (0.5, 0.5), (0.5, 0.5)),
            Anchor::TopLeft => ((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
            Anchor::TopRight => ((1.0, 1.0), (1.0, 1.0), (1.0, 1.0)),
            Anchor::BottomLeft => ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0)),
            Anchor::BottomRight => ((1.0, 0.0), (1.0, 0.0), (1.0, 0.0)),
            Anchor::Top => ((0.5, 1.0), (0.5, 1.0), (0.5, 1.0)),
            Anchor::Bottom => ((0.5, 0.0), (0.5, 0.0), (0.5, 0.0)),
            Anchor::Left => ((0.0, 0.5), (0.0, 0.5), (0.0, 0.5)),
            Anchor::Right => ((1.0, 0.5), (1.0, 0.5), (1.0, 0.5)),
            Anchor::Stretch => ((0.0, 0.0), (1.0, 1.0), (0.5, 0.5)),
        };
        rect.set_anchor_min(Vector2 { x: min.0, y: min.1 });
        rect.set_anchor_max(Vector2 { x: max.0, y: max.1 });
        rect.set_pivot(Vector2 { x: pivot.0, y: pivot.1 });
    }
}

#[derive(Builder)]
#[builder(on(String, into))]
pub struct Panel {
    name: String,
    size: Option<(f32, f32)>,
    position: Option<(f32, f32)>,
    color: Option<Color>,
    #[builder(default)]
    anchor: Anchor,
    #[builder(default = true)]
    raycast_target: bool,
}

impl Panel {
    pub fn create(self, parent: Option<&GameObject>) -> Option<GameObject> {
        let go = GameObject::new_1(&self.name)?;
        if let Some(p) = parent {
            go.get_transform()?.set_parent(p.get_transform());
        }

        if let Some(img) = go.add::<Image>()
            && let Some(mat) = assetbundle::material()
        {
            img.set_material(Some(mat));
            img.as_graphic().set_color(self.color.unwrap_or(theme().panel));
            img.as_graphic().set_raycast_target(self.raycast_target);
        }

        if let Some(rect) = go.get::<RectTransform>() {
            self.anchor.apply(&rect);
            if let Some((w, h)) = self.size {
                rect.set_size_delta(Vector2 { x: w, y: h });
            }
            if let Some((x, y)) = self.position {
                rect.set_anchored_position(Vector2 { x, y });
            }
        }
        Some(go)
    }
}

#[derive(Builder)]
#[builder(on(String, into))]
pub struct Label {
    name: String,
    text: Option<String>,
    font_size: Option<i32>,
    color: Option<Color>,
    alignment: Option<TextAnchor>,
    #[builder(default)]
    stretch: bool,
    padding: Option<(f32, f32, f32, f32)>,
    #[builder(default)]
    raycast_target: bool,
}

impl Label {
    pub fn create(self, parent: Option<&GameObject>) -> Option<GameObject> {
        let go = GameObject::new_1(&self.name)?;
        if let Some(p) = parent {
            go.get_transform()?.set_parent(p.get_transform());
        }

        let t = theme();
        if let Some(txt) = go.add::<Text>()
            && let Some(font) = assetbundle::font()
        {
            txt.set_font(Some(font.clone()));
            if let Some(mat) = font.get_material() {
                txt.as_graphic().set_material(Some(mat));
            }
            if let Some(s) = &self.text {
                txt.set_text(s);
            }
            txt.set_font_size(self.font_size.unwrap_or(t.font_size));
            txt.set_alignment(self.alignment.unwrap_or(TextAnchor::MiddleCenter));
            txt.as_graphic().set_raycast_target(self.raycast_target);
        }

        if let Some(rect) = go.get::<RectTransform>() {
            if self.stretch {
                rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
                rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
                let (l, top, r, b) = self.padding.unwrap_or((0.0, 0.0, 0.0, 0.0));
                rect.set_offset_min(Vector2 { x: l, y: b });
                rect.set_offset_max(Vector2 { x: -r, y: -top });
            }
        }
        Some(go)
    }
}
