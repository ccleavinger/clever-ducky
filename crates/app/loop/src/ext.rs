use app::App;

use crate::AppLoop;

pub trait AppLoopExt<'a> {
    fn as_loop(self) -> AppLoop<'a>;
}

impl<'a> AppLoopExt<'a> for App<'a> {
    fn as_loop(self) -> AppLoop<'a> {
        AppLoop::new(self)
    }
}
