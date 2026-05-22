use core::fmt;
use std::{
    cmp::max,
    collections::HashMap,
    fmt::{Debug, Display},
    io,
    ops::{Add, Mul, Sub},
};

//Abstract
trait Game {
    type GameTransformation;
    type GameState;
    fn transform(self, game_transformation: Self::GameTransformation) -> Self;
    fn get_state(&self) -> Self::GameState;
}

trait Board {
    type Piece;
    type Scaler: Ring;
    type Space: Coord<Self::Scaler>;
    type BoardState;
    fn get_item(&self, coord: Self::Space) -> Option<&Self::Piece>;
    fn place_and_report(&mut self, piece: Self::Piece, coord: Self::Space) -> Self::BoardState;
}

trait Ring:
    Add<Self, Output = Self> + Sub<Self, Output = Self> + Mul<Self, Output = Self> + Clone + Ord + Debug
{
}

trait Coord<T>
where
    T: Ring,
{
    fn add(self, v: Self) -> Self;
    fn scale(self, scaler: T) -> Self;
}

//Impl
#[derive(Clone, PartialEq, Eq, Debug)]
enum TicTacToePiece {
    XPiece,
    OPiece,
}

impl TicTacToePiece {
    fn flip(self) -> TicTacToePiece {
        match self {
            TicTacToePiece::XPiece => TicTacToePiece::OPiece,
            TicTacToePiece::OPiece => TicTacToePiece::XPiece,
        }
    }
}

impl Display for TicTacToePiece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TicTacToePiece::XPiece => write!(f, "X"),
            TicTacToePiece::OPiece => write!(f, "O"),
        }
    }
}

impl Ring for i32 {}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct DiscreteEuclidian<T: Ring> {
    x: T,
    y: T,
}

impl<T: Ring> Coord<T> for DiscreteEuclidian<T> {
    fn add(self, v: Self) -> Self {
        return DiscreteEuclidian {
            x: self.x + v.x,
            y: self.y + v.y,
        };
    }
    fn scale(self, scaler: T) -> Self {
        return DiscreteEuclidian {
            x: self.x * scaler.clone(),
            y: self.y * scaler,
        };
    }
}

#[derive(PartialEq, Eq, Debug, Clone)]
enum TicTacToeBoardState {
    PlacementSuccess,
    PlacementFail,
}

struct TicTacToeBoard {
    table: HashMap<DiscreteEuclidian<i32>, TicTacToePiece>,
    area: Area<i32>,
}

impl Board for TicTacToeBoard {
    type Piece = TicTacToePiece;
    type Scaler = i32;
    type Space = DiscreteEuclidian<i32>;
    type BoardState = TicTacToeBoardState;
    fn get_item(&self, coord: Self::Space) -> Option<&Self::Piece> {
        return self.table.get(&coord);
    }
    fn place_and_report(&mut self, piece: Self::Piece, coord: Self::Space) -> Self::BoardState {
        match self.get_item(coord.clone()) {
            Some(_) => TicTacToeBoardState::PlacementFail,
            None => {
                self.area = self.area.expand_by(&coord);
                self.table.insert(coord, piece);
                TicTacToeBoardState::PlacementSuccess
            }
        }
    }
}

impl TicTacToeBoard {
    fn new() -> Self {
        return TicTacToeBoard {
            table: HashMap::new(),
            area: Area::construct(0, 0, 0, 0),
        };
    }
    fn stringify(&self, region: Area<i32>) -> String {
        fn blockify_string(string: String, length: usize) -> String {
            if (&string).len() >= length {
                return string[0..length].to_string();
            }
            let tail = " ".repeat(length - (&string).len());
            return string + tail.as_str();
        }
        let needed_block_size = 1 + max(
            region.lower_right.x - region.upper_left.x,
            region.lower_right.y - region.upper_left.y,
        )
        .to_string()
        .len();
        let mut board_as_string = blockify_string("".to_string(), needed_block_size) + "|";
        for x in region.upper_left.x..=region.lower_right.x {
            board_as_string =
                board_as_string + blockify_string(x.to_string(), needed_block_size).as_str() + "|"
        }
        board_as_string += "\n";
        for coord in region.clone().into_iter() {
            if region.is_at_leftside(&coord) {
                board_as_string = board_as_string
                    + blockify_string(coord.y.to_string(), needed_block_size).as_str()
                    + "|";
            }
            let symbol = match self.get_item(coord.clone()) {
                Some(v) => v.to_string(),
                None => " ".to_string(),
            };
            board_as_string =
                board_as_string + blockify_string(symbol, needed_block_size).as_str() + "|";

            if region.is_at_rightside(&coord) {
                board_as_string += "\n"
            }
        }
        return board_as_string;
    }
}
#[derive(PartialEq, Eq, Debug, Clone)]
enum TicTacToeGameTransformation {
    Place(DiscreteEuclidian<i32>),
    Terminate,
}

#[derive(PartialEq, Eq, Debug, Clone)]
enum TicTacToeGameState {
    Initiated,
    CommandExecuted,
    CommandInvalid,
    PlacementFail,
    PlacementSuccess,
    Win(TicTacToePiece),
    Terminated,
}

struct TicTacToeGame {
    board: TicTacToeBoard,
    turn: TicTacToePiece,
    area: Area<i32>,
    state: TicTacToeGameState,
}

impl Game for TicTacToeGame {
    type GameTransformation = TicTacToeGameTransformation;
    type GameState = TicTacToeGameState;
    fn get_state(&self) -> Self::GameState {
        self.state.clone()
    }
    fn transform(mut self, game_transformation: Self::GameTransformation) -> Self {
        match game_transformation {
            TicTacToeGameTransformation::Terminate => self.state = TicTacToeGameState::Terminated,
            TicTacToeGameTransformation::Place(coord) => {
                self.area = self.area.expand_by(&coord);
                match self
                    .board
                    .place_and_report(self.turn.clone(), coord.clone())
                {
                    TicTacToeBoardState::PlacementSuccess => {
                        match self.check_winning_condition(&coord) {
                            Some(player) => self.state = TicTacToeGameState::Win(player),
                            None => {
                                self.state = TicTacToeGameState::PlacementSuccess;
                                self.turn = self.turn.flip()
                            }
                        }
                    }
                    TicTacToeBoardState::PlacementFail => {
                        self.state = TicTacToeGameState::PlacementFail
                    }
                }
            }
        }
        return self;
    }
}

impl TicTacToeGame {
    fn stringify(&self) -> String {
        self.board.stringify(self.area.clone())
            + "It's "
            + self.turn.to_string().as_str()
            + " turn."
    }
    fn check_winning_condition(&self, coord: &DiscreteEuclidian<i32>) -> Option<TicTacToePiece> {
        let count_obj = count(&self.board, &self.turn, coord, &4);

        //println!("{:#?}", count_obj);
        if count_obj.upper_left + count_obj.lower_right >= 4
            || count_obj.top + count_obj.bottom >= 4
            || count_obj.upper_right + count_obj.lower_left >= 4
            || count_obj.right + count_obj.left >= 4
        {
            Some(self.turn.clone())
        } else {
            None
        }
    }
    fn end(self) -> Self {
        self.transform(TicTacToeGameTransformation::Terminate)
    }
}

#[derive(PartialEq, Eq, Debug, Clone)]
struct Area<T: Ring> {
    upper_left: DiscreteEuclidian<T>,
    lower_right: DiscreteEuclidian<T>,
}

impl<T: Ring> Area<T> {
    fn is_contain(&self, coord: &DiscreteEuclidian<T>) -> bool {
        return self.upper_left.x <= coord.x
            && coord.x <= self.lower_right.x
            && self.upper_left.y <= coord.y
            && coord.y <= self.lower_right.y;
    }

    fn construct(upper_left_x: T, upper_left_y: T, lower_right_x: T, lower_right_y: T) -> Area<T>
    where
        T: Ring,
    {
        return Area {
            upper_left: DiscreteEuclidian {
                x: upper_left_x,
                y: upper_left_y,
            },
            lower_right: DiscreteEuclidian {
                x: lower_right_x,
                y: lower_right_y,
            },
        };
    }

    fn is_at_leftside(&self, coord: &DiscreteEuclidian<T>) -> bool {
        return self.upper_left.x == coord.x;
    }

    fn is_at_rightside(&self, coord: &DiscreteEuclidian<T>) -> bool {
        return self.lower_right.x == coord.x;
    }

    /*fn is_at_topside(&self, coord: &DiscreteEuclidian<T>) -> bool {
        return self.upper_left.y == coord.y;
    }*/

    fn is_at_bottomside(&self, coord: &DiscreteEuclidian<T>) -> bool {
        return self.lower_right.y == coord.y;
    }

    fn expand_by(&self, coord: &DiscreteEuclidian<T>) -> Self {
        if self.is_contain(coord) {
            return self.clone();
        }
        let mut new_upper_left_x = self.upper_left.x.clone();
        let mut new_upper_left_y = self.upper_left.y.clone();
        let mut new_lower_right_x = self.lower_right.x.clone();
        let mut new_lower_right_y = self.lower_right.y.clone();
        if new_lower_right_x < coord.x {
            new_lower_right_x = coord.x.clone()
        }
        if new_lower_right_y < coord.y {
            new_lower_right_y = coord.y.clone()
        }
        if new_upper_left_x > coord.x {
            new_upper_left_x = coord.x.clone()
        }
        if new_upper_left_y > coord.y {
            new_upper_left_y = coord.y.clone()
        }

        return Area::construct(
            new_upper_left_x,
            new_upper_left_y,
            new_lower_right_x,
            new_lower_right_y,
        );
    }
}

impl IntoIterator for Area<i32> {
    type Item = DiscreteEuclidian<i32>;
    type IntoIter = IterativeArea<i32>;

    fn into_iter(self) -> Self::IntoIter {
        return IterativeArea {
            coord: DiscreteEuclidian {
                x: self.upper_left.x - 1,
                y: self.upper_left.y,
            },
            area: self,
        };
    }
}

struct IterativeArea<T: Ring> {
    area: Area<T>,
    coord: DiscreteEuclidian<T>,
}

impl Iterator for IterativeArea<i32> {
    type Item = DiscreteEuclidian<i32>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.area.is_at_bottomside(&self.coord) && self.area.is_at_rightside(&self.coord) {
            return None;
        }
        if self.area.is_at_rightside(&self.coord) {
            self.coord.x = self.area.upper_left.x;
            self.coord.y = self.coord.y + 1;
            return Some(self.coord.clone());
        }
        self.coord.x = self.coord.x + 1;
        return Some(self.coord.clone());
    }
}

//logic
#[derive(Debug)]
struct Count {
    upper_left: u8,
    top: u8,
    upper_right: u8,
    right: u8,
    lower_right: u8,
    bottom: u8,
    lower_left: u8,
    left: u8,
}

fn count_with_direction(
    board: &TicTacToeBoard,
    piece: &TicTacToePiece,
    coord: &DiscreteEuclidian<i32>,
    direction: &DiscreteEuclidian<i32>,
    iteration: &u8,
) -> u8 {
    let mut counter: u8 = 0;
    let mut current_piece = board.get_item(coord.clone());
    while current_piece == Some(piece) && counter <= *iteration {
        current_piece = board.get_item(
            coord
                .clone()
                .add(direction.clone().scale(1 + counter as i32)),
        );
        counter += 1;
    }
    return counter - 1;
}

fn count(
    board: &TicTacToeBoard,
    piece: &TicTacToePiece,
    coord: &DiscreteEuclidian<i32>,
    iteration: &u8,
) -> Count {
    return Count {
        upper_left: count_with_direction(
            board,
            piece,
            coord,
            &DiscreteEuclidian { x: -1, y: -1 },
            iteration,
        ),
        top: count_with_direction(
            board,
            piece,
            coord,
            &DiscreteEuclidian { x: 0, y: -1 },
            iteration,
        ),
        upper_right: count_with_direction(
            board,
            piece,
            coord,
            &DiscreteEuclidian { x: 1, y: -1 },
            iteration,
        ),
        right: count_with_direction(
            board,
            piece,
            coord,
            &DiscreteEuclidian { x: 1, y: 0 },
            iteration,
        ),
        lower_right: count_with_direction(
            board,
            piece,
            coord,
            &DiscreteEuclidian { x: 1, y: 1 },
            iteration,
        ),
        bottom: count_with_direction(
            board,
            piece,
            coord,
            &DiscreteEuclidian { x: 0, y: 1 },
            iteration,
        ),
        lower_left: count_with_direction(
            board,
            piece,
            coord,
            &DiscreteEuclidian { x: -1, y: 1 },
            iteration,
        ),
        left: count_with_direction(
            board,
            piece,
            coord,
            &DiscreteEuclidian { x: -1, y: 0 },
            iteration,
        ),
    };
}

fn coordinate<T: Ring>(x: T, y: T) -> DiscreteEuclidian<T> {
    DiscreteEuclidian { x: x, y: y }
}

fn main() -> io::Result<()> {
    let mut game = TicTacToeGame {
        board: TicTacToeBoard::new(),
        turn: TicTacToePiece::OPiece,
        state: TicTacToeGameState::Initiated,
        area: Area::construct(0, 0, 0, 0),
    };
    loop {
        println!("--------------------------------------");
        println!("{}", game.stringify());
        println!("Input a command: ");

        let mut user_input = String::new();
        let stdin = std::io::stdin();
        stdin.read_line(&mut user_input).unwrap();

        let command: Vec<&str> = user_input.trim().split(" ").collect();
        println!("Your command is {:?}", command);
        if command.len() < 1 {
            game.state = TicTacToeGameState::Terminated;
        }
        if game.state.clone() != TicTacToeGameState::Terminated {
            game.state = TicTacToeGameState::CommandExecuted;
            match command[0] {
                "view" => game = user_command_view(command, game),
                "v" => game = user_command_view(command, game),
                "view_all" => game = user_command_view_all(game),
                "va" => game = user_command_view_all(game),
                "place" => game = user_command_place(command, game),
                "p" => game = user_command_place(command, game),
                "quit" => game = user_command_quit(game),
                "q" => game = user_command_quit(game),
                _ => game.state = TicTacToeGameState::CommandInvalid,
            }
        }
        match game.state.clone() {
            TicTacToeGameState::Initiated => println!("Initiated!"),
            TicTacToeGameState::CommandExecuted => println!("Executed."),
            TicTacToeGameState::CommandInvalid => println!("Invalid command."),
            TicTacToeGameState::PlacementSuccess => println!("Successed in placing your piece."),
            TicTacToeGameState::PlacementFail => println!("That position have been occupied."),
            TicTacToeGameState::Terminated => {
                println!("Terminated");
                break;
            }
            TicTacToeGameState::Win(player) => {
                println!("{}", game.stringify());
                println!("Player {} wins", player.to_string());
                break;
            }
        }
    }
    Ok(())
}

fn user_command_view(command: Vec<&str>, mut game: TicTacToeGame) -> TicTacToeGame {
    if command.len() < 5 {
        println!("Not enough arguments, 4 needed.");
        return game;
    }
    if command.len() > 5 {
        println!("Too much arguments, 4 needed.");
        return game;
    }
    match command[1].parse::<i32>() {
        Err(_) => {
            println!("Invalid arguments");
            game
        }
        Ok(a) => match command[2].parse::<i32>() {
            Err(_) => {
                println!("Invalid arguments");
                game
            }
            Ok(b) => match command[3].parse::<i32>() {
                Err(_) => {
                    println!("Invalid arguments");
                    game
                }
                Ok(c) => match command[4].parse::<i32>() {
                    Err(_) => {
                        println!("Invalid arguments");
                        game
                    }
                    Ok(d) => {
                        game.area = Area::construct(a, b, c, d);
                        game
                    }
                },
            },
        },
    }
}
fn user_command_view_all(mut game: TicTacToeGame) -> TicTacToeGame {
    game.area = game.board.area.clone();
    game
}
fn user_command_quit(game: TicTacToeGame) -> TicTacToeGame {
    return game.end();
}

fn user_command_place(command: Vec<&str>, game: TicTacToeGame) -> TicTacToeGame {
    if command.len() < 3 {
        println!("Not enough arguments, 2 needed.");
        return game;
    }
    if command.len() > 3 {
        println!("Too much arguments, 2 needed.");
        return game;
    }
    match command[1].parse::<i32>() {
        Err(_) => {
            println!("Invalid arguments");
            game
        }
        Ok(a) => match command[2].parse::<i32>() {
            Err(_) => {
                println!("Invalid arguments");
                game
            }
            Ok(b) => game.transform(TicTacToeGameTransformation::Place(coordinate(a, b))),
        },
    }
}
