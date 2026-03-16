# Design: Browser Snake Game with Rust/Axum + Datastar

**ID:** WRK-001
**Status:** Initial
**Created:** 2026-03-16
**PRD:** ./WRK-001_snake-game_PRD.md
**Tech Research:** ./WRK-001_snake-game_TECH_RESEARCH.md
**Mode:** Medium

## TL;DR

- **Approach:** Server-driven game loop in a Tokio task, pushing board state via Datastar `PatchElements` over a single SSE stream. Maud renders both the initial page and per-tick board fragments. Player input via POST endpoint.
- **Key decisions:** (1) Server-push SSE over client-polling — more Datastar-native, smoother gameplay. (2) Full board re-render per tick — simple, Datastar morphs the diff. (3) `GameService` trait with `Arc<dyn GameService>` state — mirrors reference project.
- **Tradeoffs:** Slightly more complex SSE setup in exchange for responsive real-time feel; full board re-render sends more bytes but eliminates change-tracking complexity.
- **Needs attention:** None

## Overview

The snake game is a single-page app served by Axum. On page load, maud renders the initial HTML with Datastar attributes. When the player starts a game, the client opens an SSE connection. A Tokio background task ticks at ~150ms intervals, advances the snake, and pushes the updated board as a `PatchElements` event. Arrow key presses POST direction changes to a separate endpoint. Game state lives entirely on the server behind a `parking_lot::Mutex`. The code follows the reference project's single-file, trait-based service pattern.

---

## System Design

### High-Level Architecture

```
Browser                          Server (Axum)
┌─────────────────┐              ┌──────────────────────┐
│                  │   GET /      │                      │
│  Initial HTML    │◄────────────│  index handler (maud) │
│  + Datastar JS   │              │                      │
│                  │              │                      │
│  data-on:keydown │  POST /dir   │  direction handler   │
│  ──────────────►│──────────────►│  → updates state     │
│                  │              │                      │
│  SSE stream      │  GET /game   │  game SSE handler    │
│  ◄───────────────│◄────────────│  → tick loop pushes  │
│  PatchElements   │              │    PatchElements     │
│  (board HTML)    │              │                      │
└─────────────────┘              └──────────┬───────────┘
                                            │
                                  ┌─────────▼──────────┐
                                  │   GameService       │
                                  │   (Arc<dyn ..>)     │
                                  │                     │
                                  │  Mutex<GameState>   │
                                  │  - snake: VecDeque  │
                                  │  - direction        │
                                  │  - food: (x, y)     │
                                  │  - score: u32       │
                                  │  - status: enum     │
                                  └─────────────────────┘
```

### Component Breakdown

#### GameState (data model)

**Purpose:** Holds all mutable game state

**Responsibilities:**
- Store snake body as `VecDeque<(u8, u8)>` (head at front)
- Store current direction and queued next direction
- Store food position, score, game status (Waiting/Playing/GameOver)

**Interfaces:**
- Read by service methods to produce board state
- Mutated by `tick()` and `change_direction()`

#### GameService trait

**Purpose:** Business logic interface, mirrors reference project pattern

**Responsibilities:**
- `state(&self) -> GameSnapshot` — snapshot of current game for rendering
- `start(&self)` — initialize/reset game
- `tick(&self) -> TickResult` — advance one frame (move snake, check collisions, spawn food)
- `change_direction(&self, dir: Direction)` — queue a direction change

**Interfaces:**
- Input: Direction enum, tick calls
- Output: GameSnapshot (grid state for rendering), TickResult (whether game continues)

**Dependencies:** `parking_lot::Mutex<GameState>`

#### InMemoryGameService

**Purpose:** Concrete implementation of GameService

**Responsibilities:**
- All game logic: movement, growth, collision detection, food spawning
- Thread-safe via `parking_lot::Mutex`

#### Handlers

**Purpose:** Axum route handlers

1. **`GET /`** — Serves initial HTML page via maud. Includes Datastar JS (CDN), the game container with `data-on:keydown` for input, and a start button.

2. **`POST /direction`** — Receives `{ "dir": "up"|"down"|"left"|"right" }`, calls `service.change_direction()`. Returns 204 No Content.

3. **`GET /game`** — SSE endpoint. Calls `service.start()`, then enters a tick loop: sleep 150ms → `service.tick()` → render board with maud → send `PatchElements`. Closes stream on game over (after sending final state).

#### Board Renderer (maud functions)

**Purpose:** Generate HTML fragments for Datastar to morph

**Responsibilities:**
- `render_page()` → full initial HTML page (DOCTYPE, head with Datastar CDN, body with game container)
- `render_board(snapshot)` → game board grid as HTML fragment with cell IDs
- `render_score(score)` → score display fragment

### Data Flow

1. **Page load:** Browser GET / → Axum returns maud-rendered HTML with Datastar JS and attributes
2. **Game start:** Player clicks Start → `data-on:click="@get('/game')"` opens SSE stream
3. **Game tick:** Tokio sleep 150ms → lock state → advance snake → unlock → maud renders board → PatchElements sent via SSE
4. **Player input:** Arrow key → `data-on:keydown` → POST /direction → service.change_direction() → applied on next tick
5. **Game over:** Tick detects collision → sends final board + game over overlay → SSE stream closes

### Key Flows

#### Flow: Game Start and Play Loop

> Player starts a game and plays until game over

1. **Page load** — GET / returns HTML with game container, start button, Datastar JS
2. **Start click** — `data-on:click="@get('/game')"` opens SSE connection
3. **Server starts game** — Handler calls `service.start()`, initializes snake at center, spawns food
4. **Tick loop begins** — Handler enters loop: sleep → tick → render → send PatchElements
5. **Board updates** — Each PatchElements contains the full board grid; Datastar morphs only changed cells
6. **Player steers** — Arrow key triggers POST /direction; direction queued for next tick
7. **Food eaten** — Tick detects head on food; snake grows, score increments, new food spawns
8. **Collision** — Tick detects wall/self collision; status → GameOver; final board + overlay sent; stream closes
9. **Restart** — Player clicks Start again; new SSE connection; fresh game

**Edge cases:**
- Reverse direction (e.g., going right, press left) — Ignored; can't reverse into yourself
- Multiple key presses between ticks — Only last direction queued is used
- Browser tab hidden — SSE closes, game effectively pauses; restart on return

#### Flow: Direction Input

> Player presses arrow key to change snake direction

1. **Keydown fires** — `data-on:keydown` on body detects arrow key
2. **POST sent** — `@post('/direction')` with direction in body
3. **Server processes** — Handler extracts direction, calls `service.change_direction()`
4. **Direction queued** — Service validates (not reverse), stores as pending direction
5. **Applied on tick** — Next tick() applies pending direction before moving

---

## Technical Decisions

### Key Decisions

#### Decision: Server-Push SSE vs Client-Poll

**Context:** Need continuous game state updates in the browser

**Decision:** Server-push SSE via Tokio task with sleep intervals

**Rationale:** More Datastar-native (SSE is its primary transport). Server controls timing precisely. Smoother than polling. Better learning value for understanding Datastar's model.

**Consequences:** Need to manage SSE stream lifecycle and async tick loop. Slightly more complex than polling but cleaner architecture.

#### Decision: Full Board Re-render Per Tick

**Context:** Need to update the visual game board each tick

**Decision:** Maud renders the entire board grid (20x20 = 400 cells) each tick. Datastar morphs the diff.

**Rationale:** A 20x20 grid is trivially small HTML. Eliminates change-tracking complexity. Datastar's morphing efficiently handles the diff on the client.

**Consequences:** Slightly more bytes per SSE event (~few KB) but massive simplicity gain.

#### Decision: GameService Trait Pattern

**Context:** Need to structure code like the reference project

**Decision:** `GameService` trait + `InMemoryGameService` + `Arc<dyn GameService>` state

**Rationale:** Directly mirrors reference project. Clean separation of game logic from HTTP handlers. Testable without HTTP.

**Consequences:** Service methods are synchronous (lock mutex, compute, return). Handlers are async (SSE streaming). Clean boundary.

#### Decision: Direction as Separate POST Endpoint

**Context:** Need to send player input from browser to server

**Decision:** Dedicated `POST /direction` endpoint, not SSE signals

**Rationale:** Simple, explicit, maps to reference project's handler pattern. No signal complexity. Datastar's `@post` is straightforward.

**Consequences:** One extra HTTP request per keypress. Negligible overhead. Direction validated and queued server-side.

### Tradeoffs Accepted

| Tradeoff | We're Accepting | In Exchange For | Why This Makes Sense |
|----------|-----------------|-----------------|---------------------|
| SSE complexity | More complex stream management | Smooth real-time updates, Datastar-native pattern | Learning Datastar properly is the goal |
| Full board re-render | ~few KB per tick over the wire | No change-tracking logic | 20x20 grid is tiny; simplicity wins |
| Single global game | Only one game at a time | No session management | Learning project, stated requirement |
| Server-side timing | Tick rate depends on server, not client | Authoritative game state | Prevents cheating, simpler state management |

---

## Alternatives Considered

### Alternative: Client-Polled Game Loop

**Summary:** Use `data-on-interval__duration.150ms="@get('/game/tick')"` to poll for state each tick instead of server-push SSE.

**How it would work:**
- Client fires GET /game/tick every 150ms
- Server computes next state and returns PatchElements as response
- No long-lived SSE connection

**Pros:**
- Simpler server implementation (stateless request-response)
- No SSE stream lifecycle management
- Each request is independent

**Cons:**
- HTTP overhead per tick (headers, connection management)
- Client controls timing (could be manipulated)
- Less "Datastar-native" — misses the core SSE pattern

**Why not chosen:** The whole point is learning Datastar's SSE model. Polling works but misses the learning goal.

### Alternative: WebSocket Instead of SSE

**Summary:** Use WebSocket for bidirectional communication (both game state pushes and direction input).

**How it would work:**
- Single WebSocket connection for everything
- Server pushes board state as HTML fragments
- Client sends direction changes over same connection

**Pros:**
- True bidirectional — no separate POST endpoint
- Lower per-message overhead

**Cons:**
- Not how Datastar works — Datastar is built on SSE, not WebSocket
- Would require custom JS, defeating the purpose
- More complex protocol

**Why not chosen:** Datastar is SSE-native. Using WebSocket would bypass Datastar entirely.

---

## Risks

| Risk | Impact | Likelihood | Mitigation |
|------|--------|------------|------------|
| Maud colon attribute issues | Can't use `data-on:keydown` syntax | Medium | Test early; fall back to raw attribute string if needed |
| SSE stream doesn't close cleanly on game over | Lingering connections | Low | Explicitly break out of tick loop; stream drops |
| Game feels laggy at 150ms tick rate | Poor gameplay | Low | Tune tick rate; 100-200ms range is standard for Snake |

---

## Integration Points

### External Dependencies

- `datastar` crate v0.3 (axum feature) — PatchElements, PatchSignals types
- `maud` crate v0.27 (axum feature) — HTML templating
- `axum` 0.8 — HTTP framework
- `tokio` (full) — Async runtime, sleep for tick timing
- `parking_lot` 0.12 — Mutex
- `serde` / `serde_json` — Direction input deserialization
- `rand` — Food position randomization
- Datastar JS via CDN — Client-side reactivity

---

## Open Questions

- None remaining. All major decisions resolved.

---

## Design Review Checklist

Before moving to SPEC:

- [x] Design addresses all PRD requirements
- [x] Key flows are documented and make sense
- [x] Tradeoffs are explicitly documented and acceptable
- [x] Integration points with existing code are identified
- [x] No major open questions remain

---

## Design Log

| Date | Activity | Outcome |
|------|----------|---------|
| 2026-03-16 | Initial design draft | Server-push SSE architecture with GameService trait, maud rendering, POST input |
| 2026-03-16 | Self-critique and refinement | Validated approach, documented alternatives and tradeoffs |
