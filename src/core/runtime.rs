use tracing::info;
use unity_libs::runtime::Callbacks;

pub struct Explorer {
    frame_count: u64
}

impl Explorer {
    pub fn new() -> Self { Self { frame_count: 0 } }
}

impl Callbacks for Explorer {
    fn on_init(&mut self) {
        info!("BA-EX initialized on main thread");
    }

    fn on_update(&mut self) { self.frame_count += 1; }

    fn on_shutdown(&mut self) {
        info!("ExampleMod shutting down after {} frames", self.frame_count);
    }
}
