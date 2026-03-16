use std::collections::VecDeque;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use async_stream::stream;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::sse::Sse;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use tower_http::services::ServeDir;
use datastar::prelude::{ElementPatchMode, PatchElements};
use maud::{html, Markup, PreEscaped, DOCTYPE};
use parking_lot::Mutex;
use rand::Rng;
use serde::Deserialize;

// Constants

const BOARD_WIDTH: u8 = 20;
const BOARD_HEIGHT: u8 = 20;
const INITIAL_SNAKE_LENGTH: u8 = 3;

// Models

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn is_opposite(&self, other: &Direction) -> bool {
        matches!(
            (self, other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GameStatus {
    Waiting,
    Playing,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Position {
    x: u8,
    y: u8,
}

struct GameState {
    snake: VecDeque<Position>,
    direction: Direction,
    next_direction: Direction,
    food: Position,
    score: u32,
    status: GameStatus,
}

#[derive(Clone, Debug)]
struct GameSnapshot {
    snake: Vec<Position>,
    food: Position,
    score: u32,
    #[cfg_attr(not(test), allow(dead_code))]
    status: GameStatus,
    board_width: u8,
    board_height: u8,
}

#[derive(Debug, PartialEq, Eq)]
enum TickResult {
    Continue,
    GameOver,
}

// Service trait

trait GameService: Send + Sync {
    fn start(&self);
    fn tick(&self) -> TickResult;
    fn change_direction(&self, dir: Direction);
    fn snapshot(&self) -> GameSnapshot;
}

// InMemoryGameService

struct InMemoryGameService {
    state: Mutex<GameState>,
}

fn initial_snake() -> VecDeque<Position> {
    let head_x = BOARD_WIDTH / 2;
    let head_y = BOARD_HEIGHT / 2;
    let mut snake = VecDeque::new();
    for i in 0..INITIAL_SNAKE_LENGTH {
        snake.push_back(Position {
            x: head_x - i,
            y: head_y,
        });
    }
    snake
}

fn spawn_food(snake: &VecDeque<Position>) -> Position {
    let mut rng = rand::rng();
    loop {
        let pos = Position {
            x: rng.random_range(0..BOARD_WIDTH),
            y: rng.random_range(0..BOARD_HEIGHT),
        };
        if !snake.contains(&pos) {
            return pos;
        }
    }
}

impl InMemoryGameService {
    fn new() -> Self {
        let snake = initial_snake();
        let food = spawn_food(&snake);
        let initial_state = GameState {
            snake,
            direction: Direction::Right,
            next_direction: Direction::Right,
            food,
            score: 0,
            status: GameStatus::Waiting,
        };
        Self {
            state: Mutex::new(initial_state),
        }
    }
}

impl GameService for InMemoryGameService {
    fn start(&self) {
        let mut state = self.state.lock();
        state.snake = initial_snake();
        state.direction = Direction::Right;
        state.next_direction = Direction::Right;
        state.food = spawn_food(&state.snake);
        state.score = 0;
        state.status = GameStatus::Playing;
    }

    fn tick(&self) -> TickResult {
        let mut state = self.state.lock();

        if state.status != GameStatus::Playing {
            return TickResult::Continue;
        }

        // Apply queued direction
        state.direction = state.next_direction;

        // Calculate new head position
        let head = state.snake[0];
        let new_head = match state.direction {
            Direction::Up => {
                if head.y == 0 {
                    state.status = GameStatus::GameOver;
                    return TickResult::GameOver;
                }
                Position {
                    x: head.x,
                    y: head.y - 1,
                }
            }
            Direction::Down => {
                if head.y >= BOARD_HEIGHT - 1 {
                    state.status = GameStatus::GameOver;
                    return TickResult::GameOver;
                }
                Position {
                    x: head.x,
                    y: head.y + 1,
                }
            }
            Direction::Left => {
                if head.x == 0 {
                    state.status = GameStatus::GameOver;
                    return TickResult::GameOver;
                }
                Position {
                    x: head.x - 1,
                    y: head.y,
                }
            }
            Direction::Right => {
                if head.x >= BOARD_WIDTH - 1 {
                    state.status = GameStatus::GameOver;
                    return TickResult::GameOver;
                }
                Position {
                    x: head.x + 1,
                    y: head.y,
                }
            }
        };

        // Check self collision
        if state.snake.contains(&new_head) {
            state.status = GameStatus::GameOver;
            return TickResult::GameOver;
        }

        // Add new head
        state.snake.push_front(new_head);

        // Check food collision
        if new_head == state.food {
            state.score += 1;
            state.food = spawn_food(&state.snake);
            // Don't remove tail — snake grows
        } else {
            state.snake.pop_back();
        }

        TickResult::Continue
    }

    fn change_direction(&self, dir: Direction) {
        let mut state = self.state.lock();
        if !state.direction.is_opposite(&dir) {
            state.next_direction = dir;
        }
    }

    fn snapshot(&self) -> GameSnapshot {
        let state = self.state.lock();
        GameSnapshot {
            snake: state.snake.iter().copied().collect(),
            food: state.food,
            score: state.score,
            status: state.status,
            board_width: BOARD_WIDTH,
            board_height: BOARD_HEIGHT,
        }
    }
}

// Rendering

fn render_page() -> Markup {
    html! {
        (DOCTYPE)
        html {
            head {
                title { "Snake Game" }
                script type="module" src="/static/datastar.js" {}
                style {
                    (PreEscaped(r#"
                        body {
                            background: #1a1a2e;
                            color: #eee;
                            font-family: monospace;
                            display: flex;
                            flex-direction: column;
                            align-items: center;
                            margin-top: 2rem;
                        }
                        .grid {
                            display: grid;
                            grid-template-columns: repeat(20, 20px);
                            grid-template-rows: repeat(20, 20px);
                            gap: 1px;
                            background: #333;
                            border: 2px solid #555;
                        }
                        .cell {
                            width: 20px;
                            height: 20px;
                        }
                        .cell.empty {
                            background: #16213e;
                        }
                        .cell.snake-head {
                            background: #00ff41;
                            border-radius: 4px;
                        }
                        .cell.snake-body {
                            background: #00cc33;
                        }
                        .cell.food {
                            background: #ff4444;
                            border-radius: 50%;
                        }
                        #score {
                            font-size: 1.5rem;
                            margin: 1rem 0;
                        }
                        .game-over {
                            position: absolute;
                            top: 50%;
                            left: 50%;
                            transform: translate(-50%, -50%);
                            background: rgba(0,0,0,0.85);
                            padding: 2rem;
                            border-radius: 8px;
                            text-align: center;
                            font-size: 1.5rem;
                        }
                        button {
                            padding: 0.75rem 1.5rem;
                            font-size: 1.2rem;
                            cursor: pointer;
                            background: #00ff41;
                            color: #1a1a2e;
                            border: none;
                            border-radius: 4px;
                            font-family: monospace;
                            font-weight: bold;
                        }
                        button:hover {
                            background: #00cc33;
                        }
                        #game-container {
                            position: relative;
                            outline: none;
                        }
                    "#))
                }
            }
            body {
                h1 { "Snake Game" }
                div id="game-container"
                    data-on:keydown__window__prevent=(PreEscaped(keydown_handler()))
                {
                    div id="score" { "Score: 0" }
                    div id="game" {}
                    div style="margin-top: 1rem;" {
                        button data-on:click="@get('/game')" { "Start Game" }
                    }
                }
            }
        }
    }
}

/// Returns the JS expression for the keydown handler.
fn keydown_handler() -> String {
    [
        "if(evt.key==='ArrowUp')fetch('/direction',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({dir:'up'})});",
        "if(evt.key==='ArrowDown')fetch('/direction',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({dir:'down'})});",
        "if(evt.key==='ArrowLeft')fetch('/direction',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({dir:'left'})});",
        "if(evt.key==='ArrowRight')fetch('/direction',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({dir:'right'})});",
    ].join("")
}

fn render_board(snapshot: &GameSnapshot) -> Markup {
    let head = snapshot.snake.first();
    html! {
        div id="score" { "Score: " (snapshot.score) }
        div id="game" class="grid" {
            @for y in 0..snapshot.board_height {
                @for x in 0..snapshot.board_width {
                    @let pos = Position { x, y };
                    @let class = if head == Some(&pos) {
                        "cell snake-head"
                    } else if snapshot.snake.contains(&pos) {
                        "cell snake-body"
                    } else if snapshot.food == pos {
                        "cell food"
                    } else {
                        "cell empty"
                    };
                    div class=(class) {}
                }
            }
        }
    }
}

fn render_game_over(score: u32) -> Markup {
    html! {
        div class="game-over" {
            p { "Game Over!" }
            p { "Final Score: " (score) }
            button data-on:click="@get('/game')" { "Play Again" }
        }
    }
}

// Handlers

#[derive(Deserialize)]
struct DirectionInput {
    dir: Direction,
}

async fn index() -> Markup {
    render_page()
}

async fn change_direction_handler(
    State(service): State<Arc<dyn GameService>>,
    Json(input): Json<DirectionInput>,
) -> impl IntoResponse {
    service.change_direction(input.dir);
    StatusCode::NO_CONTENT
}

async fn game_handler(
    State(service): State<Arc<dyn GameService>>,
) -> Sse<impl futures_core::Stream<Item = Result<axum::response::sse::Event, Infallible>>> {
    service.start();

    let stream = stream! {
        loop {
            tokio::time::sleep(Duration::from_millis(150)).await;
            let tick_result = service.tick();
            let snapshot = service.snapshot();
            let board_html = render_board(&snapshot).into_string();

            match tick_result {
                TickResult::Continue => {
                    let patch = PatchElements::new(board_html)
                        .selector("#game-container")
                        .mode(ElementPatchMode::Inner);
                    yield Ok::<_, Infallible>(patch.write_as_axum_sse_event());
                }
                TickResult::GameOver => {
                    let game_over_html = render_game_over(snapshot.score).into_string();
                    let combined = format!("{board_html}{game_over_html}");
                    let patch = PatchElements::new(combined)
                        .selector("#game-container")
                        .mode(ElementPatchMode::Inner);
                    yield Ok::<_, Infallible>(patch.write_as_axum_sse_event());
                    break;
                }
            }
        }
    };

    Sse::new(stream)
}

// Main

#[tokio::main]
async fn main() {
    let service: Arc<dyn GameService> = Arc::new(InMemoryGameService::new());

    let app = Router::new()
        .route("/", get(index))
        .route("/direction", post(change_direction_handler))
        .route("/game", get(game_handler))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(service);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

// Tests

#[cfg(test)]
mod tests {
    use super::*;

    fn make_service() -> InMemoryGameService {
        InMemoryGameService::new()
    }

    fn start_service() -> InMemoryGameService {
        let svc = make_service();
        svc.start();
        svc
    }

    fn set_food(svc: &InMemoryGameService, pos: Position) {
        svc.state.lock().food = pos;
    }

    #[test]
    fn test_creates_service() {
        let _service: Arc<dyn GameService> = Arc::new(InMemoryGameService::new());
    }

    #[test]
    fn start_initializes_game() {
        let svc = start_service();
        let snap = svc.snapshot();

        assert_eq!(snap.status, GameStatus::Playing);
        assert_eq!(snap.score, 0);
        assert_eq!(snap.snake.len(), INITIAL_SNAKE_LENGTH as usize);
        // Head should be at center
        assert_eq!(
            snap.snake[0],
            Position {
                x: BOARD_WIDTH / 2,
                y: BOARD_HEIGHT / 2
            }
        );
    }

    #[test]
    fn tick_moves_snake() {
        let svc = start_service();
        // Default direction is Right
        // Move food out of the way
        set_food(&svc, Position { x: 0, y: 0 });

        let head_before = svc.snapshot().snake[0];
        let result = svc.tick();

        assert_eq!(result, TickResult::Continue);
        let snap = svc.snapshot();
        assert_eq!(
            snap.snake[0],
            Position {
                x: head_before.x + 1,
                y: head_before.y
            }
        );
        // Length should stay the same (no food eaten)
        assert_eq!(snap.snake.len(), INITIAL_SNAKE_LENGTH as usize);
    }

    #[test]
    fn change_direction_works() {
        let svc = start_service();
        set_food(&svc, Position { x: 0, y: 0 });

        svc.change_direction(Direction::Up);
        svc.tick();

        let snap = svc.snapshot();
        // Head should have moved up from center
        assert_eq!(
            snap.snake[0],
            Position {
                x: BOARD_WIDTH / 2,
                y: BOARD_HEIGHT / 2 - 1
            }
        );
    }

    #[test]
    fn change_direction_rejects_reverse() {
        let svc = start_service();
        set_food(&svc, Position { x: 0, y: 0 });

        // Current direction is Right, try to go Left (opposite)
        svc.change_direction(Direction::Left);
        svc.tick();

        let snap = svc.snapshot();
        // Should have continued Right, not reversed
        assert_eq!(
            snap.snake[0],
            Position {
                x: BOARD_WIDTH / 2 + 1,
                y: BOARD_HEIGHT / 2
            }
        );
    }

    #[test]
    fn tick_eats_food() {
        let svc = start_service();
        let head = svc.snapshot().snake[0];

        // Place food one step to the right (where head will move)
        set_food(
            &svc,
            Position {
                x: head.x + 1,
                y: head.y,
            },
        );

        let result = svc.tick();
        assert_eq!(result, TickResult::Continue);

        let snap = svc.snapshot();
        assert_eq!(snap.score, 1);
        // Snake should have grown by 1
        assert_eq!(snap.snake.len(), INITIAL_SNAKE_LENGTH as usize + 1);
    }

    #[test]
    fn tick_wall_collision() {
        let svc = start_service();
        set_food(&svc, Position { x: 0, y: 0 });

        // Move right until we hit the wall
        let head = svc.snapshot().snake[0];
        let steps_to_wall = BOARD_WIDTH - 1 - head.x;

        for _ in 0..steps_to_wall {
            let result = svc.tick();
            assert_eq!(result, TickResult::Continue);
        }

        // Next tick should hit the wall
        let result = svc.tick();
        assert_eq!(result, TickResult::GameOver);
        assert_eq!(svc.snapshot().status, GameStatus::GameOver);
    }

    #[test]
    fn tick_self_collision() {
        let svc = start_service();
        set_food(&svc, Position { x: 0, y: 0 });

        // Grow the snake enough to collide with itself
        // We need a snake long enough to loop back on itself
        // Manually set up a snake that will collide
        {
            let mut state = svc.state.lock();
            state.snake = VecDeque::from(vec![
                Position { x: 5, y: 5 }, // head
                Position { x: 5, y: 4 },
                Position { x: 6, y: 4 },
                Position { x: 6, y: 5 },
                Position { x: 6, y: 6 }, // tail wraps around
            ]);
            state.direction = Direction::Right;
            state.next_direction = Direction::Right;
        }

        // Moving right will put head at (6, 5) which is occupied
        let result = svc.tick();
        assert_eq!(result, TickResult::GameOver);
        assert_eq!(svc.snapshot().status, GameStatus::GameOver);
    }

    #[test]
    fn food_spawns_not_on_snake() {
        let mut snake = VecDeque::new();
        // Fill most of the board with snake
        for x in 0..BOARD_WIDTH {
            for y in 0..BOARD_HEIGHT - 1 {
                snake.push_back(Position { x, y });
            }
        }
        // Leave only the last row partially open
        let food = spawn_food(&snake);
        assert!(!snake.contains(&food));
    }

    #[test]
    fn tick_noop_when_not_playing() {
        let svc = make_service();
        // Status is Waiting, tick should be a no-op
        let result = svc.tick();
        assert_eq!(result, TickResult::Continue);
    }
}
