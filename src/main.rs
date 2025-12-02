use std::{io, time::Duration};

use clap::Parser;
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, KeyCode, KeyModifiers},
    layout::{Constraint, Layout, Rect},
    widgets::{Block, Paragraph},
};
// use serialmock::SerialMock;
use serialport::SerialPort;
use tui_input::{Input, backend::crossterm::EventHandler};

mod serialmock;
mod xxd;

#[derive(Debug, Parser)]
struct Args {
    path: String,

    #[arg(short)]
    baud_rate: u32,
}

#[derive(Default)]
enum InputMode {
    #[default]
    Buffered,
    Raw,
}

#[derive(Default)]
enum ViewMode {
    #[default]
    Utf8,
    Hex,
}

struct Context {
    rx_buffer: Vec<u8>,

    serialport: Box<dyn SerialPort>,
    running: bool,

    input: Input,
    input_mode: InputMode,

    view_mode: ViewMode,
}

impl Context {
    pub fn new(serialport: Box<dyn SerialPort>) -> Self {
        Self {
            rx_buffer: Vec::new(),

            serialport,
            running: true,

            input: Input::default(),
            input_mode: InputMode::default(),

            view_mode: ViewMode::default(),
        }
    }
}

fn render_input(frame: &mut Frame, context: &Context, area: Rect) {
    // keep 2 for borders and 1 for cursor
    let width = area.width.max(3) - 3;
    let scroll = context.input.visual_scroll(width as usize);
    let input = Paragraph::new(context.input.value())
        .scroll((0, scroll as u16))
        .block(Block::bordered().title("Input"));
    frame.render_widget(input, area);

    if matches!(context.input_mode, InputMode::Buffered) {
        let x = context.input.visual_cursor().max(scroll) - scroll + 1;
        frame.set_cursor_position((area.x + x as u16, area.y + 1))
    }
}

fn render_output(frame: &mut Frame, context: &Context, area: Rect) {
    let content = match context.view_mode {
        ViewMode::Utf8 => {
            String::from_utf8(context.rx_buffer.clone()).unwrap_or("Unable to decode utf-8".into())
        }
        ViewMode::Hex => xxd::dump(&context.rx_buffer),
    };

    let main_text = Paragraph::new(content).block(Block::bordered());

    frame.render_widget(main_text, area);
}

fn render(frame: &mut Frame, context: &Context) {
    let [main_area, input_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(3)]).areas(frame.area());

    render_output(frame, context, main_area);
    render_input(frame, context, input_area);
}

fn update(context: &mut Context) -> io::Result<()> {
    // Poll serialport
    if context.serialport.bytes_to_read().unwrap_or(0) > 0 {
        let mut buffer = [0; 32];
        let bytes_read = context.serialport.read(&mut buffer).unwrap_or(0);
        if bytes_read > 0 {
            context.rx_buffer.extend_from_slice(&buffer[0..bytes_read]);
        }
    }

    // Poll events
    if event::poll(Duration::from_millis(32))? {
        let event = event::read()?;
        match event {
            event::Event::Key(key_event) => {
                if key_event.modifiers == KeyModifiers::CONTROL {
                    match key_event.code {
                        KeyCode::Char('c') => {
                            context.running = false;
                            return Ok(());
                        }
                        KeyCode::Char('i') => {
                            context.input_mode = match context.input_mode {
                                InputMode::Raw => InputMode::Buffered,
                                InputMode::Buffered => InputMode::Raw,
                            };
                            return Ok(());
                        }
                        KeyCode::Char('o') => {
                            context.view_mode = match context.view_mode {
                                ViewMode::Utf8 => ViewMode::Hex,
                                ViewMode::Hex => ViewMode::Utf8,
                            };
                            return Ok(());
                        }
                        KeyCode::Char('x') => {
                            context.rx_buffer.clear();
                            return Ok(());
                        }
                        _ => {}
                    }
                }

                match context.input_mode {
                    InputMode::Raw => match key_event.code {
                        KeyCode::Char(c) => {
                            // A char is at most 4 bytes wide
                            let mut buffer = [0u8; 4];
                            let slice = c.encode_utf8(&mut buffer);

                            context.serialport.write_all(slice.as_bytes())?;
                        }
                        KeyCode::Enter => context.serialport.write_all(&[0x0D, 0x0A])?,
                        _ => {}
                    },
                    InputMode::Buffered => match key_event.code {
                        KeyCode::Enter => {
                            let value = context.input.value_and_reset();
                            if !value.is_empty() {
                                context.serialport.write_all(value.as_bytes())?;
                                context.serialport.write_all(&[0x0D, 0x0A])?;
                            }
                        }
                        _ => {
                            context.input.handle_event(&event);
                        }
                    },
                }
            }
            _ => {}
        }
    }

    Ok(())
}

fn run(mut terminal: DefaultTerminal, serialport: Box<dyn SerialPort>) -> io::Result<()> {
    let mut context = Context::new(serialport);

    while context.running {
        terminal.draw(|f| render(f, &context))?;
        update(&mut context)?;
    }

    Ok(())
}

fn main() {
    let args = Args::parse();
    let serialport = serialport::new(args.path, args.baud_rate)
        .open()
        .expect("Unable to open specified port");
    // let serialport = Box::new(SerialMock::default());

    let terminal = ratatui::init();
    let result = run(terminal, serialport);
    ratatui::restore();

    if let Err(e) = result {
        #[cfg(debug_assertions)]
        eprintln!("{e:?}");
        eprintln!("{e}");
    }
}
