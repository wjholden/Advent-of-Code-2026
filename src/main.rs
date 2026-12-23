use advent_of_code_2026::Solver;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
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
    ( $tx:expr, $days:expr, $module:ident, $day:expr, $input:expr ) => {{
        let tx = $tx.clone();
        std::thread::spawn(move || {
            let parse_start = Instant::now();
            let solver = advent_of_code_2026::$module::Puzzle::new($input);
            let parse_time = Some(parse_start.elapsed());
            let solve_start = Instant::now();
            let (part1, part2) = solver.solve();
            let solve_time = Some(solve_start.elapsed());

            let _ = tx.send((
                $day - 1,
                GridElement {
                    part1: part1.to_string(),
                    part2: part2.to_string(),
                    parse_time,
                    solve_time,
                    day: $day,
                },
            )); // intentionally suppress result
        });
        $days += 1;
    }};
}

const ROWS: usize = 3;
const COLS: usize = 4;
const NAMES: [&str; 12] = [
    "Dusty Shed",
    "Fulminating Farmland",
    "Foggy Forest",
    "Perilous Pier",
    "Rhythmic Factory",
    "Obscured Airfield",
    "Lava Flows",
    "Word Pass",
    "Peaceful Parlor",
    "Icy Expanse",
    "Sprawling Warehouse",
    "Unfathomable Workshop",
];

// This is mostly modeled after https://ratatui.rs/tutorials/counter-app/basic-app/
// and https://ratatui.rs/recipes/layout/grid/.
fn main() -> io::Result<()> {
    let (tx, rx) = std::sync::mpsc::channel::<(usize, GridElement)>();

    let elements = std::array::from_fn(|i| GridElement {
        day: i + 1,
        ..GridElement::default()
    });

    let mut days = 0;
    parallel_solve!(tx, days, day01, 1, include_str!("../puzzles/day01.txt"));
    parallel_solve!(tx, days, day02, 2, include_str!("../puzzles/day02.txt"));
    parallel_solve!(tx, days, day03, 3, include_str!("../puzzles/day03.txt"));
    parallel_solve!(tx, days, day04, 4, include_str!("../puzzles/day04.txt"));
    parallel_solve!(tx, days, day05, 5, include_str!("../puzzles/day05.txt"));
    parallel_solve!(tx, days, day06, 6, include_str!("../puzzles/day06.txt"));
    parallel_solve!(tx, days, day07, 7, include_str!("../puzzles/day07.txt"));
    parallel_solve!(tx, days, day08, 8, include_str!("../puzzles/day08.txt"));
    parallel_solve!(tx, days, day09, 9, include_str!("../puzzles/day09.txt"));
    parallel_solve!(tx, days, day10, 10, include_str!("../puzzles/day10.txt"));
    parallel_solve!(tx, days, day11, 11, include_str!("../puzzles/day11.txt"));
    parallel_solve!(tx, days, day12, 12, include_str!("../puzzles/day12.txt"));

    drop(tx);

    let mut app = App { elements, rx };
    ratatui::run(|terminal| app.run(terminal, days))
}

pub struct App {
    elements: [GridElement; ROWS * COLS],
    rx: Receiver<(usize, GridElement)>,
}

#[derive(Default)]
struct GridElement {
    part1: String,
    part2: String,
    parse_time: Option<Duration>,
    solve_time: Option<Duration>,
    day: usize,
}

impl Display for GridElement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Part 1: {}", self.part1)?;
        writeln!(f, "Part 2: {}", self.part2)?;
        if let Some(parse_time) = self.parse_time {
            writeln!(f, "Parse: {parse_time:.2?}")?;
        }
        if let Some(solve_time) = self.solve_time {
            writeln!(f, "Solve: {solve_time:.2?}")?;
        }
        Ok(())
    }
}

impl Widget for &GridElement {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(format!("{}", self))
            .block(
                Block::bordered()
                    .title(format!("Day {:02}: {}", self.day, NAMES[self.day - 1]))
                    .padding(Padding::uniform(1)),
            )
            .render(area, buf);
    }
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal, days: usize) -> io::Result<()> {
        let mut days = days;
        loop {
            while let Ok((index, grid_element)) = self.rx.try_recv() {
                self.elements[index] = grid_element;
                days -= 1;
            }

            terminal.draw(|frame| self.draw(frame))?;

            if (days == 0 || event::poll(std::time::Duration::from_millis(50))?)
                && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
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

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area())
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let total_parse: Duration = self.elements.iter().filter_map(|e| e.parse_time).sum();
        let total_solve: Duration = self.elements.iter().filter_map(|e| e.solve_time).sum();
        let total_time = total_parse + total_solve;

        let title = Line::from("Advent of Code 2026").bold().fg(Yellow);
        let trailer = Line::from(format!(
            "https://github.com/wjholden/Advent-of-Code-2026 | Parse: {:.2?} | Solve: {:.2?} | Total: {:.2?}",
            total_parse, total_solve, total_time,
        ));
        let block = Block::new()
            .title(title.centered())
            .title_bottom(trailer.centered());
        let inner = block.inner(area);

        let col_constraints = (0..COLS).map(|_| Constraint::Ratio(1, COLS as u32));
        let row_constraints = (0..ROWS).map(|_| Constraint::Min(8));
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
