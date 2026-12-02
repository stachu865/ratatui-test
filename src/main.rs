use std::time::{Duration, Instant};
use color_eyre::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders};
use ratatui::style::Color;
use ratatui::{DefaultTerminal, Frame};

const TICK_RATE: Duration = Duration::from_millis(300);
fn main() -> Result<()>{
    color_eyre::install()?;
    let _ = ratatui::run(|terminal| App::default().run(terminal));
    Ok(())
}
#[derive(Debug,Default)]
pub struct App{
    count: i64,
    exit: bool,
}
impl App{
    
    pub fn run(&mut self,terminal: &mut DefaultTerminal) -> Result<()>{
        let mut last_tick = Instant::now();
        while !self.exit{
            terminal.draw(|frame| self.draw(frame))?;    
            
            let timeout = TICK_RATE.saturating_sub(last_tick.elapsed());
            
            if event::poll(timeout)? {
                if let Ok(Event::Key(key)) = event::read(){
                    let _ = self.handle_events(key);
                }
            }

            if last_tick.elapsed() >= TICK_RATE{
                self.on_tik();
                last_tick = Instant::now();
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let b = Block::default()
        .borders(Borders::all())
        .title(Line::from(String::from("count: ".to_owned()+&self.count.to_string()))
                ).style(Color::Cyan);    
        frame.render_widget(b, frame.area());
    }

    fn handle_events(&mut self,key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('q') => {self.exit=true;}
            _ => {}
        }
        Ok(())
    }
    fn on_tik(&mut self){
        self.count += 1;
    }
}
