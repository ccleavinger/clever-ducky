use anyhow::Ok;
use app::App;
use app_loop::AppLoopExt;
use crossterm::event::Event;
use tokio::main;

#[main]
async fn main() -> anyhow::Result<()> {
    ratatui::run(|terminal| {
        App::new(terminal)
            .as_loop()
            .handle_event(|app, event| match event {
                Event::Key(k) => {
                    if let Some(c) = k.code.as_char()
                        && c == 'q'
                    {
                        app.should_run = false;
                    }
                }
                _ => {}
            })
            .render(|_, frame| {
                frame.render_widget("Hello world", frame.area());

                Ok(())
            })
            .run()
    })?;

    Ok(())
}
