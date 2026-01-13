use il2cpp_resolver::StaticCell;

use super::builder::{next_window_id, root, DockSide, FloatingWindow};

static WINDOW: StaticCell<FloatingWindow> = StaticCell::new();

pub fn create() {
    let Some(r) = root() else { return };
    let id = next_window_id();

    if let Some(w) = FloatingWindow::new_docked(id, &r, "Inspector", DockSide::Right, 320.0) {
        WINDOW.set(w);
    }
}

pub fn update() {
    WINDOW.with_mut(|w| {
        if let Some(w) = w
            && let Some(req) = w.update()
        {
            w.undock(req.mouse_pos, req.cursor_offset);
        }
    });
}

pub fn shutdown() {
    if let Some(w) = WINDOW.take() {
        w.destroy();
    }
}

pub fn set_visible(visible: bool) {
    WINDOW.with(|w| {
        if let Some(w) = w {
            w.set_active(visible);
        }
    });
}
