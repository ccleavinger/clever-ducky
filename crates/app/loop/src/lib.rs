mod ext;

use app_context::AppContext;
use crossterm::event::Event;
pub use ext::AppLoopExt;

use app::App;
use ratatui::Frame;

pub struct AppLoop<'a> {
    app: App<'a>,
    render_func: Option<Box<dyn FnMut(&AppContext, &mut Frame) -> anyhow::Result<()> + 'a>>,
    handle_ct_event: Option<Box<dyn FnMut(&mut App, Event) + 'a>>,
}

impl<'a> AppLoop<'a> {
    pub fn new(app: App<'a>) -> Self {
        Self {
            app,
            render_func: None,
            handle_ct_event: None,
        }
    }

    pub fn render(
        mut self,
        f: impl FnMut(&AppContext, &mut Frame) -> anyhow::Result<()> + 'a,
    ) -> Self {
        self.render_func = Some(Box::new(f));

        self
    }

    pub fn handle_event(mut self, f: impl FnMut(&mut App, Event) + 'a) -> Self {
        self.handle_ct_event = Some(Box::new(f));

        self
    }
}

impl AppLoop<'_> {
    pub fn run(mut self) -> anyhow::Result<()> {
        while self.app.should_run {
            if let Some(eh) = &mut self.handle_ct_event {
                if let Some(event) = self.app.events()? {
                    (eh)(&mut self.app, event);
                }
            }

            if let Some(r) = &mut self.render_func {
                let app_ctx = self.app.context().clone();

                self.app.draw(|frame| r(&app_ctx, frame))?;
            }
        }
        Ok(())
    }
}
