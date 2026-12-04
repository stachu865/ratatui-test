use std::time::{Duration, Instant};
use color_eyre::Result;
use ratatui::layout::HorizontalAlignment::Center;
use std::result::Result::Ok;
//crossterm
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent,KeyEventKind::{Press,Release}};
//style
use ratatui::{style::{Style,Color,Stylize},widgets::{BorderType}};
//widgets
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::text::{Line,Span};
//layout
use ratatui::layout::{Rect};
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
    is_press: bool,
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
        let mut areas: Vec<Rect> = Vec::new();
        for i in 0..2 {
            areas.push(Rect::new(0, (i*2)+1, frame.area().width, 1));
        }
        let f = Block::bordered().border_type(BorderType::Rounded).border_style(Style::new().fg(Color::Yellow)).style(Style::new().bg(Color::Black));
        let counter_text = Line::from(vec![
            Span::raw("counter: ").style(Style::new().fg(Color::White)),
            Span::raw(format!("{}",self.count)).style(Style::new().fg(Color::LightGreen)),
        ]);
        let tick_m_text = Line::from(vec![
            Span::raw("ticks: ").style(Style::new().fg(Color::White)),
            Span::raw(format!("{}",self.tiks)).style(Style::new().fg(Color::Magenta)),
        ]);
        let counter = Paragraph::new(counter_text).alignment(Center);
        let tick_m = Paragraph::new(tick_m_text).alignment(Center);
        frame.render_widget(f, frame.area());
        frame.render_widget(counter, areas[0]);
        frame.render_widget(tick_m, areas[1]);
    }

    fn handle_events(&mut self,key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => {self.exit=true;}
            KeyCode::Right => {if key.kind == Press && !self.is_press{self.count+=1;self.is_press=true;}else{if key.kind == Release{self.is_press=false;}}}
            KeyCode::Left => {if key.kind == Press && !self.is_press{self.count-=1;self.is_press=true;}else{if key.kind == Release{self.is_press=false;}}}
            _ => {}
        }
        Ok(())
    }
    fn on_tik(&mut self){
        self.tiks += 1;
    }
}
