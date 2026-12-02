use std::time::{Duration, Instant};
use color_eyre::Result;
use ratatui::style::Stylize;
use std::result::Result::Ok;
//crossterm
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent,KeyEventKind::Press};
//style
use ratatui::{style::{Color},widgets::{BorderType}};
//widgets
use ratatui::widgets::{Block, Borders, Paragraph};
//ratatui-core
use ratatui::{DefaultTerminal, Frame};

const TICK_RATE: Duration = Duration::from_millis(500);
fn main() -> Result<()>{
    color_eyre::install()?;
    let _ = ratatui::run(|terminal| App::default().run(terminal));
    Ok(())
}
#[derive(Debug,Default)]
pub struct App{
    count: i64,
    tiks: u64,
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
        let couter = Paragraph::new(format!("count: {}",self.count))
        .block(Block::new().borders(Borders::all()).border_type(BorderType::Rounded).border_style(Color::Cyan).bg(Color::Black))
        .centered().style(Color::LightGreen);

        let tik_meter = Paragraph::new(format!("ticks: {}",self.tiks))
        .block(Block::bordered())
        .centered().style(Color::Yellow);

        frame.render_widget(b, frame.area());
        
    }

    fn handle_events(&mut self,key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {self.exit=true;}
            KeyCode::Right => {if key.kind == Press{self.count += 1;}}
            KeyCode::Left => {if key.kind == Press{self.count -= 1;}}
            _ => {}
        }
        Ok(())
    }
    fn on_tik(&mut self){
        self.tiks += 1;
    }
}
