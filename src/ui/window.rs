use il2cpp_resolver::{Handle, Static, StaticBool};
use tracing::info;
use unity_libs::core_module::{Color, GameObject, KeyCode, Object, RectTransform, Screen};
use unity_libs::input_legacy_module::Input;
use unity_libs::math::Vector2;
use unity_libs::text_rendering_module::TextAnchor;
use unity_libs::ui::{CanvasScaler, GraphicRaycaster, Image, Text};
use unity_libs::ui_module::{Canvas, RenderMode};

use crate::features::assetbundle;

static UI_VISIBLE: StaticBool = StaticBool::new(false);
static CANVAS_GO: Handle<GameObject> = Handle::new();
static WINDOW_GO: Handle<GameObject> = Handle::new();
static IS_DRAGGING: StaticBool = StaticBool::new(false);
static DRAG_OFFSET: Static<Vector2> = Static::new(Vector2 { x: 0.0, y: 0.0 });

pub fn init() {
    if create_ui().is_some() {
        info!("UI ready, press F6 to toggle");
    }
}

pub fn update() {
    if Input::get_key_down(KeyCode::F6) {
        toggle_ui();
    }
    if UI_VISIBLE.get() {
        handle_drag();
    }
}

pub fn shutdown() {
    if let Some(canvas) = CANVAS_GO.take() {
        Object::destroy_immediate(Some(canvas.as_object()), false);
    }
}

fn toggle_ui() {
    if let Some(window) = WINDOW_GO.get() {
        let visible = UI_VISIBLE.toggle();
        window.set_active(visible);
    }
}

fn create_ui() -> Option<()> {
    let canvas_go = GameObject::new_1("BAEXCanvas")?;
    CANVAS_GO.set(canvas_go);
    Object::dont_destroy_on_load(Some(canvas_go.as_object()));

    let canvas = canvas_go.add::<Canvas>()?;
    canvas.set_render_mode(RenderMode::ScreenSpaceOverlay);
    canvas.set_sorting_order(9999);

    canvas_go.add::<CanvasScaler>();
    canvas_go.add::<GraphicRaycaster>();

    let panel_go = GameObject::new_1("Panel")?;
    WINDOW_GO.set(panel_go);
    panel_go.get_transform()?.set_parent(canvas_go.get_transform());

    if let Some(image) = panel_go.add::<Image>() {
        if let Some(mat) = assetbundle::material() {
            image.set_material(Some(mat));
        }
        if let Some(bg) = assetbundle::background() {
            image.set_sprite(Some(bg));
        }
        image.as_graphic().set_color(Color { r: 0.15, g: 0.15, b: 0.15, a: 0.95 });
    }

    if let Some(rect) = panel_go.get::<RectTransform>() {
        rect.set_anchor_min(Vector2 { x: 0.5, y: 0.5 });
        rect.set_anchor_max(Vector2 { x: 0.5, y: 0.5 });
        rect.set_pivot(Vector2 { x: 0.5, y: 0.5 });
        rect.set_size_delta(Vector2 { x: 400.0, y: 300.0 });
        rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
    }

    create_title_bar(&panel_go);
    panel_go.set_active(false);
    Some(())
}

fn create_title_bar(parent: &GameObject) -> Option<()> {
    let title_go = GameObject::new_1("TitleBar")?;
    title_go.get_transform()?.set_parent(parent.get_transform());

    if let Some(image) = title_go.add::<Image>() {
        if let Some(mat) = assetbundle::material() {
            image.set_material(Some(mat));
        }
        image.as_graphic().set_color(Color { r: 0.08, g: 0.08, b: 0.08, a: 1.0 });
    }

    if let Some(rect) = title_go.get::<RectTransform>() {
        rect.set_anchor_min(Vector2 { x: 0.0, y: 1.0 });
        rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
        rect.set_pivot(Vector2 { x: 0.5, y: 1.0 });
        rect.set_size_delta(Vector2 { x: 0.0, y: 30.0 });
        rect.set_anchored_position(Vector2 { x: 0.0, y: 0.0 });
    }

    let text_go = GameObject::new_1("TitleText")?;
    text_go.get_transform()?.set_parent(title_go.get_transform());

    if let Some(text) = text_go.add::<Text>() {
        if let Some(font) = assetbundle::font() {
            text.set_font(Some(font));
        }
        if let Some(mat) = assetbundle::material() {
            text.as_graphic().set_material(Some(mat));
        }
        text.set_font_size(16);
        text.set_text("BA-EX");
        text.set_alignment(TextAnchor::MiddleLeft);
        text.as_graphic().set_color(Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 });
    }

    if let Some(rect) = text_go.get::<RectTransform>() {
        rect.set_anchor_min(Vector2 { x: 0.0, y: 0.0 });
        rect.set_anchor_max(Vector2 { x: 1.0, y: 1.0 });
        rect.set_offset_min(Vector2 { x: 10.0, y: 0.0 });
        rect.set_offset_max(Vector2 { x: -40.0, y: 0.0 });
    }
    Some(())
}

fn handle_drag() -> Option<()> {
    let window_go = WINDOW_GO.get()?;
    let rect = window_go.get::<RectTransform>()?;
    let mouse_pos = Input::get_mouse_position();

    if Input::get_mouse_button_down(0) {
        let pos = rect.get_anchored_position();
        let size = rect.get_size_delta();
        let cx = Screen::get_width() as f32 / 2.0;
        let cy = Screen::get_height() as f32 / 2.0;
        let wx = cx + pos.x;
        let wy = cy + pos.y;

        let in_title = mouse_pos.x >= wx - size.x / 2.0
            && mouse_pos.x <= wx + size.x / 2.0
            && mouse_pos.y >= wy + size.y / 2.0 - 30.0
            && mouse_pos.y <= wy + size.y / 2.0;

        if in_title {
            IS_DRAGGING.set(true);
            DRAG_OFFSET.set(Vector2 { x: mouse_pos.x - wx, y: mouse_pos.y - wy });
        }
    }

    if Input::get_mouse_button_up(0) {
        IS_DRAGGING.set(false);
    }

    if IS_DRAGGING.get() && Input::get_mouse_button(0) {
        let off = DRAG_OFFSET.get();
        let cx = Screen::get_width() as f32 / 2.0;
        let cy = Screen::get_height() as f32 / 2.0;
        rect.set_anchored_position(Vector2 { x: mouse_pos.x - off.x - cx, y: mouse_pos.y - off.y - cy });
    }
    Some(())
}
