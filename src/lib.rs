mod core;
mod ui;
mod features;

use std::thread::spawn;

use ctor::{ctor, dtor};

use crate::core::bootstrap;

#[ctor]
fn on_attach() { spawn(bootstrap::run); }

#[dtor]
fn on_detach() { bootstrap::shutdown(); }
