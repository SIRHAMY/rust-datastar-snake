# SPEC: Browser Snake Game with Rust/Axum + Datastar

**ID:** WRK-001
**Status:** Draft
**Created:** 2026-03-16
**PRD:** ./WRK-001_snake-game_PRD.md
**Execution Mode:** human-in-the-loop
**New Agent Per Phase:** yes
**Max Review Attempts:** 3

## TL;DR

- **Phases:** 4 phases (1 Low, 2 Med, 1 Med)
- **Approach:** Build bottom-up: project scaffold → game logic with tests → HTTP handlers + maud rendering → Datastar SSE integration + polish
- **Key risks:** Maud colon attribute compatibility with Datastar's `data-on:keydown`; SSE stream lifecycle management
- **Needs attention:** None

## Context

This is a greenfield Rust project. We're building a browser-based Snake game to learn Datastar's SSE-driven reactivity model with a Rust backend. The code should follow the structural patterns from the reference project at `/home/sirhamy/Code/hamy-labs-code-examples/rust/2026-03_axum-web-api/src/main.rs` — specifically the service trait pattern, `Arc<dyn Service>` state, `parking_lot::Mutex`, and section-commented single-file organization.

## Approach

Build bottom-up in a single `src/main.rs`:
1. Set up the Cargo project with all dependencies
2. Implement game logic (models, service trait, service impl) with unit tests — no HTTP yet
3. Add HTTP handlers and maud rendering — serve a page, accept direction input, set up SSE endpoint
4. Wire Datastar integration — PatchElements over SSE, keyboard input via `data-on:keydown`, styling and polish

Each phase leaves a compilable, testable codebase. Game logic is fully tested before HTTP is added. HTTP works before Datastar is wired in.

**Patterns to follow:**

- `/home/sirhamy/Code/hamy-labs-code-examples/rust/2026-03_axum-web-api/src/main.rs` — service trait, `Arc<dyn Service>` state, section comments, test organization
- `/home/sirhamy/Code/hamy-labs-code-examples/rust/2026-03_axum-web-api/Cargo.toml` — edition 2024, dependency style

**Implementation boundaries:**

- Single `src/main.rs` file (split only if clearly needed)
- No multiplayer, no persistence, no authentication
- Do not over-engineer — this is a learning project

## Phase Summary

| Phase | Name | Complexity | Description |
|-------|------|------------|-------------|
| 1 | Project Scaffold + Models | Low | Cargo project, all types/enums, service trait, empty service impl |
| 2 | Game Logic + Tests | Med | Full InMemoryGameService implementation with unit tests for all game mechanics |
| 3 | HTTP Handlers + Maud Rendering | Med | Index page, direction endpoint, SSE game endpoint, maud render functions |
| 4 | Datastar Integration + Polish | Med | Wire PatchElements into SSE, keyboard input via Datastar attributes, styling, game over/restart |

**Ordering rationale:** Types must exist before logic (P1→P2). Logic must work before HTTP wraps it (P2→P3). HTTP must exist before Datastar wires into it (P3→P4).

---

## Phases

---

### Phase 1: Project Scaffold + Models

> Set up Cargo project with all dependencies, define all types and traits

**Phase Status:** not_started

**Complexity:** Low

**Goal:** A compiling Rust project with all data types, enums, the `GameService` trait, and a skeleton `InMemoryGameService` (methods can `todo!()`).

**Files:**

- `Cargo.toml` — create — all dependencies
- `src/main.rs` — create — models, enums, service trait, skeleton impl, empty main
- `justfile` — create — `just run` and `just test` commands

**Patterns:**

- Follow reference project's `Cargo.toml` for edition, dependency style
- Follow reference project's section comment organization: `// Models`, `// Errors`, `// Service trait`, etc.

**Tasks:**

- [ ] Initialize Cargo project (`cargo init`) or create `Cargo.toml` manually
- [ ] Add dependencies: `axum = "0.8"`, `tokio = { version = "1", features = ["full"] }`, `datastar = { version = "0.3", features = ["axum"] }`, `maud = { version = "0.27", features = ["axum"] }`, `serde = { version = "1", features = ["derive"] }`, `serde_json = "1"`, `parking_lot = "0.12"`, `rand = "0.9"`
- [ ] Define `Direction` enum (Up, Down, Left, Right) with Deserialize
- [ ] Define `GameStatus` enum (Waiting, Playing, GameOver)
- [ ] Define `Position` type as `(u8, u8)` or a small struct
- [ ] Define `GameState` struct (snake: `VecDeque<Position>`, direction: Direction, next_direction: Direction, food: Position, score: u32, status: GameStatus)
- [ ] Define `GameSnapshot` struct (clone/copy of state for rendering — snake positions, food, score, status, board dimensions)
- [ ] Define `TickResult` enum or struct (Continue, GameOver)
- [ ] Define `GameService` trait with methods: `start(&self)`, `tick(&self) -> TickResult`, `change_direction(&self, dir: Direction)`, `snapshot(&self) -> GameSnapshot`
- [ ] Create `InMemoryGameService` struct with `Mutex<GameState>`, implement trait with `todo!()` bodies
- [ ] Define board constants: `BOARD_WIDTH: u8 = 20`, `BOARD_HEIGHT: u8 = 20`
- [ ] Add `#[tokio::main] async fn main()` that just prints "Snake game starting..."
- [ ] Create `justfile` with `run` and `test` recipes

**Verification:**

- [ ] `cargo build` succeeds
- [ ] `cargo clippy` passes
- [ ] Code organization matches reference project style (section comments, trait-based)

**Commit:** `[WRK-001][P1] Feature: Project scaffold with game types and service trait`

**Notes:**

The `todo!()` bodies in the service impl will be filled in Phase 2. This phase establishes all the types so Phase 2 can focus purely on logic.

---

### Phase 2: Game Logic + Tests

> Implement all game mechanics in InMemoryGameService with comprehensive unit tests

**Phase Status:** not_started

**Complexity:** Med

**Goal:** Fully working game logic — snake movement, food eating/growth, collision detection, direction validation — all tested without any HTTP code.

**Files:**

- `src/main.rs` — modify — fill in InMemoryGameService methods, add tests module

**Patterns:**

- Follow reference project's test organization: `#[cfg(test)] mod tests` with helper functions like `make_service()` and `create_test_*`

**Tasks:**

- [ ] Implement `InMemoryGameService::new()` with default state (snake at center, initial direction Right, random food)
- [ ] Implement `start(&self)` — reset game state to initial position, status → Playing
- [ ] Implement `snapshot(&self)` — lock, clone relevant state into GameSnapshot, unlock
- [ ] Implement `change_direction(&self, dir: Direction)` — validate not reverse of current direction, store as next_direction
- [ ] Implement `tick(&self) -> TickResult`:
  - Apply next_direction to direction
  - Calculate new head position based on direction
  - Check wall collision (out of bounds) → GameOver
  - Check self collision (new head overlaps body) → GameOver
  - Check food collision → grow (don't remove tail), increment score, spawn new food
  - Normal move → add new head, remove tail
  - Return TickResult::Continue or TickResult::GameOver
- [ ] Implement food spawning helper — random position not on snake body
- [ ] Write test: `start_initializes_game` — snake at center, status Playing, score 0
- [ ] Write test: `tick_moves_snake` — snake advances one cell in current direction
- [ ] Write test: `change_direction_works` — direction changes on next tick
- [ ] Write test: `change_direction_rejects_reverse` — pressing opposite direction is ignored
- [ ] Write test: `tick_eats_food` — snake grows, score increments when head hits food
- [ ] Write test: `tick_wall_collision` — game over when snake hits wall
- [ ] Write test: `tick_self_collision` — game over when snake hits own body
- [ ] Write test: `food_spawns_not_on_snake` — new food position is not occupied by snake

**Verification:**

- [ ] `cargo test` — all tests pass
- [ ] `cargo clippy` passes
- [ ] Game logic is correct: movement, growth, collision all work as expected
- [ ] No HTTP code in this phase — pure game logic

**Commit:** `[WRK-001][P2] Feature: Game logic implementation with unit tests`

**Notes:**

For deterministic tests, consider passing food position into `start()` or using a seeded RNG. The simplest approach: tests can call `start()` then manually set food position via a test helper or by making `GameState` fields accessible in test cfg.

---

### Phase 3: HTTP Handlers + Maud Rendering

> Add Axum handlers, maud page/board rendering, and SSE game endpoint

**Phase Status:** not_started

**Complexity:** Med

**Goal:** A running web server that serves the game page, accepts direction input, and streams game state over SSE. The SSE endpoint sends raw HTML strings for now (Datastar wiring comes in Phase 4).

**Files:**

- `src/main.rs` — modify — add handlers, maud render functions, router setup, update main()

**Patterns:**

- Follow reference project's handler pattern: `async fn handler(State(service): State<Arc<dyn GameService>>) -> impl IntoResponse`
- Follow reference project's router setup: `Router::new().route(...).with_state(service)`

**Tasks:**

- [ ] Add `render_page()` maud function — full HTML page with:
  - DOCTYPE, html, head (title, Datastar CDN script, inline CSS for grid)
  - Body with game container div (id="game"), score display (id="score"), start button
  - Datastar attributes on start button: `data-on:click="@get('/game')"` (test maud colon attribute support)
  - Datastar attributes on body/container for keyboard: `data-on:keydown` (details in P4, placeholder for now)
- [ ] Add `render_board(snapshot: &GameSnapshot)` maud function — renders the game grid:
  - CSS grid container with `BOARD_WIDTH` x `BOARD_HEIGHT` cells
  - Each cell has `id="cell-{row}-{col}"` and a CSS class based on content (empty, snake-head, snake-body, food)
  - Score display with `id="score"`
- [ ] Add `render_game_over(score: u32)` maud function — game over overlay with final score and restart prompt
- [ ] Implement `index` handler — `GET /` → returns `render_page()` as maud Markup (IntoResponse)
- [ ] Implement `change_direction_handler` — `POST /direction` → deserialize Direction from JSON body, call `service.change_direction()`, return 204
- [ ] Implement `game_handler` — `GET /game` → SSE endpoint:
  - Call `service.start()`
  - Enter async loop: `tokio::time::sleep(Duration::from_millis(150))`, call `service.tick()`, render board with maud, send as SSE event
  - On TickResult::GameOver, send final board + game over overlay, break loop
  - Use `axum::response::sse::Sse` with a stream (or datastar crate's streaming utilities)
- [ ] Update `main()`:
  - Create `Arc<dyn GameService>` from `InMemoryGameService::new()`
  - Set up Router with routes: `GET /`, `POST /direction`, `GET /game`
  - Bind to `0.0.0.0:3000`, serve
- [ ] Update justfile with a `curl` test command for direction endpoint

**Verification:**

- [ ] `cargo build` succeeds
- [ ] `cargo run` starts server on port 3000
- [ ] `GET /` returns HTML page (check in browser — should see a page with a start button)
- [ ] `POST /direction` with `{"dir": "up"}` returns 204
- [ ] `GET /game` returns SSE stream (check with `curl -N localhost:3000/game` — should see events)
- [ ] `cargo test` still passes (no regressions)
- [ ] `cargo clippy` passes

**Commit:** `[WRK-001][P3] Feature: HTTP handlers, maud rendering, and SSE game endpoint`

**Notes:**

At this point the game is technically playable but the Datastar integration isn't complete — the SSE events may not be in the right Datastar format yet, and keyboard input isn't wired. Phase 4 completes the integration.

For the SSE stream, we may need `datastar::prelude::PatchElements` or manual SSE event formatting. Explore what the `datastar` crate's Axum integration provides. If `PatchElements` works cleanly, use it. If not, fall back to raw `axum::response::sse::Event`.

---

### Phase 4: Datastar Integration + Polish

> Wire Datastar PatchElements into SSE, keyboard input via Datastar attributes, styling, game over/restart

**Phase Status:** not_started

**Complexity:** Med

**Goal:** A fully playable snake game in the browser — Datastar morphs board updates, arrow keys control the snake, game over shows overlay with restart option, looks decent.

**Files:**

- `src/main.rs` — modify — update SSE to use PatchElements, finalize Datastar attributes in maud, add CSS styling

**Tasks:**

- [ ] Update `game_handler` SSE to use `datastar::prelude::PatchElements`:
  - Each tick: render board with maud → `.into_string()` → `PatchElements::new(html)` with selector `#game`
  - Also send score update as either a second PatchElements (selector `#score`) or include score in board render
  - On game over: send game over overlay as PatchElements
- [ ] Wire keyboard input in `render_page()`:
  - Add `data-on:keydown` to the game container or body element
  - Map ArrowUp/ArrowDown/ArrowLeft/ArrowRight to `@post('/direction')` with appropriate direction JSON body
  - Ensure container has `tabindex="0"` or use `window` as listener target if Datastar supports it
  - Test that direction POSTs fire correctly on arrow key presses
- [ ] Wire start button:
  - `data-on:click="@get('/game')"` — verify this opens SSE stream and Datastar processes PatchElements events
- [ ] Wire restart:
  - After game over, show a "Play Again" button with `data-on:click="@get('/game')"`
  - Clicking it should start a fresh game and resume SSE
- [ ] Add CSS styling in the page head:
  - Grid layout for the board (fixed cell size, e.g., 20px x 20px)
  - Colors: green for snake head, lighter green for body, red for food, dark background for board
  - Score display styled
  - Game over overlay (semi-transparent background, centered text)
  - Start/restart button styling
- [ ] Test full game flow in browser:
  - Load page → click Start → game runs → arrow keys steer → eat food → score increases → hit wall/self → game over → restart
- [ ] Tune tick rate if needed (adjust from 150ms if too fast/slow)
- [ ] Handle edge case: prevent arrow key page scrolling (`event.preventDefault()` if Datastar supports it, or use `__prevent` modifier)

**Verification:**

- [ ] Game is playable end-to-end in browser at `localhost:3000`
- [ ] Arrow keys change snake direction (no page scrolling)
- [ ] Snake grows on food, score updates
- [ ] Wall collision and self collision trigger game over
- [ ] Game over screen shows with final score
- [ ] "Play Again" restarts the game
- [ ] Visual distinction between head, body, food, and empty cells
- [ ] `cargo test` still passes
- [ ] `cargo clippy` passes

**Commit:** `[WRK-001][P4] Feature: Datastar integration, keyboard input, styling, and game polish`

**Notes:**

This is the phase where we discover if maud handles Datastar's colon attributes correctly. If `data-on:click` doesn't work in maud, try:
- Using maud's `(PreEscaped(...))` for raw attribute output
- Or using the `data-on-click` hyphenated form if Datastar supports it

The `datastar` crate's `PatchElements` should handle SSE event formatting. Check the crate's Axum examples for the exact streaming pattern (likely involves `asynk_strim::stream_fn` or similar).

---

## Final Verification

- [ ] All phases complete
- [ ] All PRD must-have criteria met:
  - [ ] Rust/Axum backend serves game page with maud HTML
  - [ ] Game state managed server-side
  - [ ] Real-time UI updates via Datastar SSE
  - [ ] Arrow key input sent to server
  - [ ] Snake grows on food, score increments
  - [ ] Game over on wall/self collision
  - [ ] Code structure mirrors reference project
- [ ] All PRD should-have criteria met:
  - [ ] Start/restart functionality
  - [ ] Score display
  - [ ] Visual distinction (head, body, food)
  - [ ] Playable game speed
- [ ] Tests pass
- [ ] No regressions
- [ ] Code reviewed

## Execution Log

| Phase | Status | Commit | Notes |
|-------|--------|--------|-------|

## Followups Summary

### Critical

### High

### Medium

### Low

## Design Details

### Key Types

```rust
// Board constants
const BOARD_WIDTH: u8 = 20;
const BOARD_HEIGHT: u8 = 20;

type Position = (u8, u8); // (x, y) — 0-indexed

#[derive(Clone, Copy, PartialEq, Deserialize)]
enum Direction { Up, Down, Left, Right }

#[derive(Clone, Copy, PartialEq)]
enum GameStatus { Waiting, Playing, GameOver }

#[derive(Clone, PartialEq)]
enum TickResult { Continue, GameOver }

struct GameState {
    snake: VecDeque<Position>,
    direction: Direction,
    next_direction: Direction,
    food: Position,
    score: u32,
    status: GameStatus,
}

#[derive(Clone)]
struct GameSnapshot {
    snake: Vec<Position>,  // head is first
    food: Position,
    score: u32,
    status: GameStatus,
    width: u8,
    height: u8,
}

trait GameService: Send + Sync {
    fn start(&self);
    fn tick(&self) -> TickResult;
    fn change_direction(&self, dir: Direction);
    fn snapshot(&self) -> GameSnapshot;
}

struct InMemoryGameService {
    state: Mutex<GameState>,
}
```

### Architecture Details

The SSE game handler creates an async stream that:
1. Calls `service.start()` to reset state
2. Loops: sleep 150ms → `service.tick()` → `service.snapshot()` → maud renders board → `PatchElements::new(html.into_string())` yielded to stream
3. On `TickResult::GameOver`: sends final board + game over overlay, then stream ends

Direction input is a separate non-SSE `POST /direction` endpoint. The direction is queued as `next_direction` and applied at the start of each `tick()`.

### Design Rationale

See Design doc for full rationale. Key points:
- Server-push SSE chosen over client-polling for Datastar-native learning
- Full board re-render per tick chosen for simplicity (20x20 grid is tiny)
- Service trait pattern chosen to mirror reference project

---

## Retrospective

[Fill in after completion]

### What worked well?

### What was harder than expected?

### What would we do differently next time?
