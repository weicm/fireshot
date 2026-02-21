pub mod input_map;

use crate::app::contract::AppCommand;

pub trait CommandSink {
    fn send(&mut self, command: AppCommand);
}
