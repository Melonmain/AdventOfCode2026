use std::collections::HashSet;
use std::fmt::{self, Display, Formatter};
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum Board {
    Obstruction = 0,
    Trace = 1,
    Vertical = 2,
    Horizontal = 3,
    BottomRight = 5,
    BottomLeft = 7,
    TopRight = 11,
    TopLeft = 13,
}

impl Display for Board {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Board::Obstruction => {
                write!(f, "#")
            }
            Board::Trace => {
                write!(f, ".")
            }
            Board::Vertical => {
                write!(f, "|")
            }
            Board::Horizontal => {
                write!(f, "-")
            }
            Board::BottomRight => {
                write!(f, "F")
            }
            Board::BottomLeft => {
                write!(f, "7")
            }
            Board::TopRight => {
                write!(f, "L")
            }
            Board::TopLeft => {
                write!(f, "J")
            }
        }
    }
}

fn print_board(board: &Vec<Vec<Board>>) {
    for row in board {
        for cell in row {
            print!("{}", cell);
        }
        println!();
    }
}

fn build_row(text: String) -> Vec<Board> {
    let mut row: Vec<Board> = Vec::new();
    for c in text.chars() {
        row.push(match c {
            '#' => Board::Obstruction,
            '.' => Board::Trace,
            '|' => Board::Vertical,
            '-' => Board::Horizontal,
            'F' => Board::BottomRight,
            '7' => Board::BottomLeft,
            'L' => Board::TopRight,
            'J' => Board::TopLeft,
            _ => panic!("{} not found", c),
        });
    }
    row
}

fn build_board(filename: &str) -> Vec<Vec<Board>> {
    let mut board: Vec<Vec<Board>> = Vec::new();
    if let Ok(mainboard) = read_lines(filename) {
        for row in mainboard.map_while(Result::ok) {
            board.push(build_row(row));
        }
    }
    board
}

fn basic_fill(board: &mut Vec<Vec<Board>>) -> usize {
    use Board::*;
    let mut changes = 0;
    let height = board.len();

    for y in 0..height {
        let width = board[y].len();
        for x in 0..width {
            if board[y][x] != Trace {
                continue;
            }

            let mut possibilities = HashSet::from([
                Vertical,
                Horizontal,
                BottomRight,
                BottomLeft,
                TopRight,
                TopLeft,
            ]);

            // Left
            if x == 0 {
                possibilities.retain(|b| !matches!(b, Horizontal | BottomLeft | TopLeft));
            } else {
                match board[y][x - 1] {
                    Trace => {}
                    Horizontal | BottomRight | TopRight => {
                        possibilities.retain(|b| matches!(b, Horizontal | BottomLeft | TopLeft));
                    }
                    _ => {
                        possibilities.retain(|b| !matches!(b, Horizontal | BottomLeft | TopLeft));
                    }
                }
            }

            // Right
            if x == width - 1 {
                possibilities.retain(|b| !matches!(b, Horizontal | BottomRight | TopRight));
            } else {
                match board[y][x + 1] {
                    Trace => {}
                    Horizontal | BottomLeft | TopLeft => {
                        possibilities.retain(|b| matches!(b, Horizontal | BottomRight | TopRight));
                    }
                    _ => {
                        possibilities.retain(|b| !matches!(b, Horizontal | BottomRight | TopRight));
                    }
                }
            }

            // Up
            if y == 0 {
                possibilities.retain(|b| !matches!(b, Vertical | TopRight | TopLeft));
            } else {
                match board[y - 1][x] {
                    Trace => {}
                    Vertical | BottomRight | BottomLeft => {
                        possibilities.retain(|b| matches!(b, Vertical | TopRight | TopLeft));
                    }
                    _ => {
                        possibilities.retain(|b| !matches!(b, Vertical | TopRight | TopLeft));
                    }
                }
            }

            // Down
            if y == height - 1 {
                possibilities.retain(|b| !matches!(b, Vertical | BottomRight | BottomLeft));
            } else {
                match board[y + 1][x] {
                    Trace => {}
                    Vertical | TopRight | TopLeft => {
                        possibilities.retain(|b| matches!(b, Vertical | BottomRight | BottomLeft));
                    }
                    _ => {
                        possibilities.retain(|b| !matches!(b, Vertical | BottomRight | BottomLeft));
                    }
                }
            }

            if possibilities.len() == 1 {
                board[y][x] = possibilities.into_iter().next().unwrap();
                changes += 1;
            }
        }
    }

    changes
}

fn calculate_cost(board: &Vec<Vec<Board>>) -> usize {
    let mut cost = 0;
    for y in 0..board.len() {
        for x in 0..board[y].len() {
            if board[y][x] == Board::Trace {
                continue;
            }
            cost += board[y][x] as usize * (y + 1 + x * 1000);
        }
    }
    cost
}

fn main() {
    println!("Hello, world!");
    let mut board = build_board("./mainboard");
    loop {
        if basic_fill(&mut board) == 0 {
            break;
        }
    }
    print_board(&board);
    print!("{}", calculate_cost(&board));
}
