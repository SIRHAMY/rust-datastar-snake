# Change: Browser Snake Game with Rust/Axum + Datastar

**Status:** Proposed
**Created:** 2026-03-16
**Author:** sirhamy

## TL;DR

- **Problem:** Want to explore Datastar's real-time reactivity model with a Rust backend through a hands-on project
- **Solution:** Build a classic Snake game served by Axum, using Datastar for real-time UI updates and maud for HTML templating
- **Key criteria:** Playable snake game in browser, powered by Datastar SSE events from Rust/Axum backend, maud-generated markup
- **Needs attention:** None

## Problem Statement

Datastar is a hypermedia framework that enables real-time, reactive UIs using Server-Sent Events (SSE) — no heavy JavaScript frameworks required. To understand how Datastar works with a Rust backend, we need a project that exercises its core features: SSE-driven state updates, server-side rendering, and client-side reactivity via data attributes.

A Snake game is an ideal vehicle: it requires continuous state updates (game tick), user input handling (direction changes), and dynamic UI rendering (the grid) — all of which map well to Datastar's model.

## User Stories / Personas

- **Player** - Opens the game in a browser and plays Snake. Expects responsive controls, visible score, and classic snake gameplay (eat food, grow, avoid walls/self).
- **Developer (sirhamy)** - Wants to learn Datastar patterns with Rust, and produce a shareable example that follows the same structural patterns as the reference Axum project.

## Desired Outcome

A browser-based Snake game where:
1. The player navigates to `localhost:3000` and sees a snake game board
2. They can start a game and control the snake with arrow keys
3. The game state (snake position, food, score) lives on the server
4. The UI updates in real-time via Datastar's SSE mechanism
5. The snake grows when eating food, and the game ends on collision with walls or self
6. The code follows the same structural patterns as the reference Axum project (service trait, Arc state, organized sections)

## Success Criteria

### Must Have

- [ ] Rust/Axum backend serves the game page with maud-generated HTML
- [ ] Game state managed server-side (snake position, direction, food, score)
- [ ] Real-time UI updates via Datastar SSE events
- [ ] Arrow key input sent to server to change snake direction
- [ ] Snake grows when eating food, score increments
- [ ] Game over on wall collision or self collision
- [ ] Code structure mirrors reference project (service trait pattern, Arc<dyn Service> state, organized sections)

### Should Have

- [ ] Start/restart game functionality
- [ ] Score display
- [ ] Visual distinction between snake head, body, and food
- [ ] Game speed that feels playable (not too fast, not too slow)

### Nice to Have

- [ ] Game over screen with final score
- [ ] Speed increases as snake grows
- [ ] Simple styling that looks decent

## Scope

### In Scope

- Single-player snake game
- Server-side game state management
- Datastar-driven frontend updates via SSE
- Maud HTML templating
- Axum HTTP server with the reference project's structural patterns

### Out of Scope

- Multiplayer support
- Persistent high scores / database
- Authentication
- Mobile touch controls
- Production deployment
- Complex graphics or animations beyond simple grid cells

## Non-Functional Requirements

- **Performance:** Game tick should feel responsive (~100-200ms intervals). Input handling should feel immediate.
- **Platform Support:** Modern desktop browsers (Chrome, Firefox). No mobile requirement.

## Constraints

- Must use Rust with Axum 0.8 as the web framework
- Must use Datastar for frontend reactivity (SSE-based updates)
- Must use maud for server-side HTML generation
- Should use similar dependencies to reference project where applicable (parking_lot, tokio, etc.)
- Single `main.rs` file to match reference project style (unless complexity demands otherwise)

## Dependencies

- **Depends On:** Datastar JS library (CDN), `datastar` crate (v0.3, with `axum` feature), maud crate
- **Blocks:** Nothing

## Risks

- [x] ~~Datastar's Rust ecosystem support may be limited~~ — Official `datastar` crate (v0.3.1) exists with Axum integration
- [ ] Game tick timing via SSE may feel laggy compared to client-side game loops — mitigated by keeping tick rate reasonable

## Open Questions

- [x] ~~Does a `datastar` crate exist for Rust/Axum?~~ — Yes, `datastar = { version = "0.3", features = ["axum"] }` from starfederation
- [x] ~~Per-player sessions?~~ — Single global game state for learning purposes

## References

- Reference Axum project: `/home/sirhamy/Code/hamy-labs-code-examples/rust/2026-03_axum-web-api/src/main.rs`
- Datastar documentation: https://data-star.dev/
