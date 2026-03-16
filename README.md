# Rust Datastar Snake

A browser-based Snake game built with Rust/Axum on the backend and [Datastar](https://data-star.dev/) for real-time UI updates. Game state lives entirely on the server — the browser is a dumb terminal that renders what the server sends and forwards keyboard input.

Built using [High Level Rust](https://hamy.xyz/blog/2026-01_high-level-rust) patterns on top of the [Simple Rust Web API](https://hamy.xyz/blog/2026-03_simple-rust-web-api) structure.

## How It Works

- **Axum** serves the initial HTML page (rendered with [maud](https://maud.lambda.xyz/))
- Clicking "Start Game" opens an **SSE (Server-Sent Events)** connection to the server
- A server-side tick loop runs every 150ms: advance the snake, check collisions, render the board as HTML, and push it to the browser as a Datastar `PatchElements` event
- Datastar morphs only the changed parts of the DOM — no full page reloads
- Arrow key presses POST direction changes to a separate endpoint, applied on the next tick
- Game over on wall or self collision, with a restart option

## Tech Stack

- **Rust** — Axum 0.8, Tokio, parking_lot, maud, serde
- **Datastar** v1.0.0-RC.8 — SSE-driven hypermedia framework (~32KB, vendored in `static/`)
- **No JS build step** — Datastar is a single script tag, all logic is server-side

## Running

```bash
cargo run
```

Open http://localhost:3000 and click "Start Game". Arrow keys to steer.

## Tests

```bash
cargo test
```

Game logic (movement, collision, food spawning, direction validation) is tested independently of the HTTP layer.

## Project Structure

Everything lives in `src/main.rs`, organized by section:

- **Models** — Direction, GameStatus, Position, GameState, GameSnapshot, TickResult
- **Service trait** — `GameService` with `start`, `tick`, `change_direction`, `snapshot`
- **InMemoryGameService** — All game logic behind a `parking_lot::Mutex`
- **Rendering** — Maud functions for the page, board grid, and game over overlay
- **Handlers** — `GET /` (page), `POST /direction` (input), `GET /game` (SSE stream)
- **Tests** — Unit tests for the service layer
