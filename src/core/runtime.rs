use tracing::info;
use unity_libs::runtime::Callbacks;

use crate::features::assetbundle;
use crate::ui;

pub struct Explorer {
    frame_count: u64,
}

impl Explorer {
    pub fn new() -> Self {
        Self { frame_count: 0 }
    }
}

impl Callbacks for Explorer {
    fn on_init(&mut self) {
        info!("BA-EX initialized on main thread");
        assetbundle::init();
        ui::init();
    }

    fn on_update(&mut self) {
        self.frame_count += 1;
        ui::update();
    }

    fn on_shutdown(&mut self) {
        info!("BA-EX shutting down after {} frames", self.frame_count);
        ui::shutdown();
        assetbundle::shutdown();
    }
}
