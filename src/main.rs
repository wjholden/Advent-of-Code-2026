use advent_of_code_2026::Solver;
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color::Yellow, Stylize},
    text::Line,
    widgets::{Block, Padding, Paragraph, Widget},
};
use std::{
    fmt::Display,
    io,
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

macro_rules! parallel_solve {
    ( $tx:expr, $module:ident, $day:expr, $input:expr ) => {{
        let tx = $tx.clone();
        std::thread::spawn(move || {
            let start = Instant::now();
            let solver = advent_of_code_2026::$module::Puzzle::new($input);
            let (part1, part2) = solver.solve();
            let time = Some(start.elapsed());

            let _ = tx.send((
                $day - 1,
                GridElement {
                    part1,
                    part2,
                    time,
                    day: $day,
                },
            )); // intentionally suppress result
        });
    }};
}

const ROWS: usize = 3;
const COLS: usize = 4;

// This is mostly modeled after https://ratatui.rs/tutorials/counter-app/basic-app/
// and https://ratatui.rs/recipes/layout/grid/.
fn main() -> io::Result<()> {
    let (tx, rx) = std::sync::mpsc::channel::<(usize, GridElement)>();

    let elements = std::array::from_fn(|i| GridElement {
        day: i + 1,
        ..GridElement::default()
    });

    parallel_solve!(tx, day01, 1, "");
    parallel_solve!(tx, day02, 2, "this might take a while");

    let mut app = App { elements, rx };
    ratatui::run(|terminal| app.run(terminal))
}

pub struct App {
    elements: [GridElement; ROWS * COLS],
    rx: Receiver<(usize, GridElement)>,
}

#[derive(Default)]
struct GridElement {
    part1: String,
    part2: String,
    time: Option<Duration>,
    day: usize,
}

impl Display for GridElement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Part 1: {}", self.part1)?;
        writeln!(f, "Part 2: {}", self.part2)?;
        if let Some(t) = self.time {
            write!(f, "Time: {t:.2?}")?;
        }
        Ok(())
    }
}

impl Widget for &GridElement {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(format!("{}", self))
            .block(
                Block::bordered()
                    .title(format!("Day {:02}", self.day))
                    .padding(Padding::uniform(1)),
            )
            .render(area, buf);
    }
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            while let Ok((index, grid_element)) = self.rx.try_recv() {
                self.elements[index] = grid_element;
            }

            terminal.draw(|frame| self.draw(frame))?;

            if event::poll(std::time::Duration::from_millis(1000 / 20))? {
                if let Event::Key(key) = event::read()? {
                    let is_ctrl_c = key.code == KeyCode::Char('c')
                        && key
                            .modifiers
                            .contains(crossterm::event::KeyModifiers::CONTROL);
                    if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) || is_ctrl_c {
                        break Ok(());
                    }
                }
            }
        }
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area())
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from("Advent of Code 2026").bold().fg(Yellow);
        let trailer = Line::from("https://github.com/wjholden/Advent-of-Code-2026");
        let block = Block::new()
            .title(title.centered())
            .title_bottom(trailer.centered());
        let inner = block.inner(area);

        let col_constraints = (0..COLS).map(|_| Constraint::Ratio(1, COLS as u32));
        let row_constraints = (0..ROWS).map(|_| Constraint::Ratio(1, ROWS as u32));
        let horizontal = Layout::horizontal(col_constraints).spacing(0);
        let vertical = Layout::vertical(row_constraints).spacing(0);

        let mut elements = self.elements.iter();
        let rows = vertical.split(inner);
        for &row in rows.iter() {
            for &col in horizontal.split(row).iter() {
                elements
                    .next()
                    .expect("12 cells for 12 days")
                    .render(col, buf);
            }
        }

        block.render(area, buf);
    }
}
