# Tech Research: Browser Snake Game with Rust/Axum + Datastar

**ID:** WRK-001
**Status:** Complete
**Created:** 2026-03-16
**PRD:** ./WRK-001_snake-game_PRD.md
**Mode:** Medium

## TL;DR

- **Researched:** How to combine Datastar SSE reactivity, maud HTML templating, and Axum for a real-time game
- **Key finding:** Official `datastar` crate (v0.3) with Axum feature provides `PatchElements`/`PatchSignals` types that integrate directly with Axum SSE responses
- **Recommended approach:** Server-driven game loop pushing board state via single SSE stream, with POST endpoint for direction input
- **Concerns:** Maud + Datastar colon attributes (`data-on:keydown`) need testing; SSE connection lifecycle in background tabs
- **Needs attention:** None

## Overview

We need to understand how three technologies — Datastar (hypermedia reactivity), maud (compile-time HTML), and Axum (Rust web framework) — combine to deliver a real-time browser game. Key questions: How does the `datastar` crate produce SSE events? How does maud generate HTML fragments for Datastar to morph? How do we handle keyboard input and game tick loops?

## Research Questions

- [x] How does the `datastar` Rust crate integrate with Axum?
- [x] What SSE event format does Datastar expect?
- [x] How does maud generate HTML that works with Datastar's morphing?
- [x] How should keyboard input flow from browser to server?
- [x] What patterns exist for real-time game loops with SSE?
- [x] What patterns from the reference project carry over?

---

## External Research

### Landscape Overview

Datastar (~11 KB) is a hypermedia-first framework combining backend-driven DOM updates (like htmx) with frontend reactivity (like Alpine.js) using standard `data-*` HTML attributes. It communicates via SSE where the server pushes DOM patches and signal updates. The Rust ecosystem has first-class support through the official `datastar` crate (v0.3.2) with an `axum` feature, and `maud` (v0.27.0) provides compile-time HTML templating. Together these form a full-stack Rust approach to real-time web apps without any JavaScript build step.

### Common Patterns & Approaches

#### Pattern: SSE-Driven DOM Patching

**How it works:** Server opens an SSE stream and sends `datastar-patch-elements` events containing HTML fragments. Datastar morphs these into the DOM by matching element IDs.

**When to use:** Any time the server needs to push UI updates — game state, scoreboards, the board itself.

**Tradeoffs:**
- Pro: Server is authoritative, no client-side state management
- Con: SSE is unidirectional; client-to-server needs separate HTTP requests

#### Pattern: Signal-Based Reactivity

**How it works:** `data-signals` declares reactive state on the client. Signals are referenced with `$signalName` in expressions. Server can patch signals via `datastar-patch-signals` events.

**When to use:** Game metadata (score, game-over status) that the client displays reactively.

**Tradeoffs:**
- Pro: Lightweight client state for UI concerns
- Con: Must keep server as source of truth for game logic

#### Pattern: Server-Driven Game Loop

**How it works:** A Tokio background task ticks at fixed intervals, computes next state, pushes board as `PatchElements` over a long-lived SSE stream.

**When to use:** Games where the server is authoritative over timing and state.

**Tradeoffs:**
- Pro: Clean separation, server controls pacing
- Con: Requires managing per-session async tasks and SSE streams

#### Pattern: Client-Polled Game Loop (Alternative)

**How it works:** `data-on-interval__duration.200ms="@get('/game/tick')"` fires requests at regular intervals.

**When to use:** Simpler setup if server-push isn't needed.

**Tradeoffs:**
- Pro: Simpler — no long-lived SSE management
- Con: Adds latency, more HTTP overhead, less smooth

### Technologies & Tools

| Technology | Purpose | Pros | Cons |
|------------|---------|------|------|
| `datastar` crate v0.3 | Rust SDK for Datastar SSE events | Official, types for PatchElements/PatchSignals/ExecuteScript, Axum integration | Requires Rust 1.85+, edition 2024 |
| `maud` v0.27 | Compile-time HTML templating | Type-safe, no runtime errors, `IntoResponse` for Axum | Need `.into_string()` for PatchElements |
| Datastar JS (CDN) | Client-side reactivity | ~11 KB, no build step, `<script type="module">` | Need to test colon attributes with maud |
| `parking_lot` | Fast mutex | No poisoning, faster than std | - |
| `tokio` | Async runtime | Full-featured, SSE streaming support | - |

### Standards & Best Practices

- **Server as source of truth:** All game logic on server; client is a dumb renderer
- **Stable element IDs:** Every patchable element needs a unique `id` for Datastar morphing
- **Minimal payloads:** Send full board each tick — Datastar's morpher handles diffing
- **Debounce input:** Process direction changes per tick, not per keystroke
- **Single SSE stream:** One long-lived connection for game updates, not multiple

### Common Pitfalls

| Pitfall | Why It's a Problem | How to Avoid |
|---------|-------------------|--------------|
| Missing element IDs | Datastar morphing breaks without stable IDs | Give every cell a unique `id` like `cell-{row}-{col}` |
| Multiple SSE connections | Browser limits ~6 per domain (HTTP/1.1) | Use single long-lived SSE stream for game state |
| Background tab SSE closure | Datastar closes SSE when tab is hidden | Accept this as "pause" behavior, or use `openWhenHidden` |
| Maud colon attributes | `data-on:click` has colons that may need special handling in maud | Test early; may need raw attribute syntax |
| GET for signals with large data | GET serializes as query params with URL length limits | Use POST for input |
| Maud Markup to PatchElements | `PatchElements::new()` takes String, not Markup | Call `.into_string()` on maud Markup |

### Key Learnings

- The `datastar` crate provides `PatchElements::new(html_string)` with `.selector()` and `.mode()` methods
- `ReadSignals<T>` is an Axum extractor for deserializing incoming Datastar signals
- Datastar examples use `asynk_strim::stream_fn` with a `Yielder` for async SSE streams
- CDN URL: `https://cdn.jsdelivr.net/gh/starfederation/[email protected]/bundles/datastar.js`

---

## Internal Research

### Existing Codebase State

The project is greenfield (empty directory). The reference project at `/home/sirhamy/Code/hamy-labs-code-examples/rust/2026-03_axum-web-api/` establishes the patterns to follow.

**Reference project patterns:**
- `src/main.rs` — Single-file architecture with section comments (Models, Errors, Service trait, Handlers, Tests, Main)
- `Cargo.toml` — Edition 2024, axum 0.8, tokio full, serde with derive+rc, parking_lot, light_clone, uuid

### Reusable Patterns from Reference

- **`Arc<dyn ServiceTrait>` as Axum state** — Same pattern for `GameService`
- **`parking_lot::Mutex` for shared state** — Snake game state behind mutex
- **Custom error enum with `IntoResponse`** — Game-specific errors
- **Section-commented single file** — Same organization approach
- **Justfile** — `just run` and test commands
- **Edition 2024** — Same

### Constraints from Existing Code

- **Synchronous service methods** — Reference uses non-async trait methods; fine for in-memory game state
- **Single-file structure** — May need to split if game logic + rendering gets large, but start single-file
- **JSON API only** — Reference has no HTML rendering; need to add maud + SSE on top

---

## PRD Concerns

| PRD Assumption | Research Finding | Implication |
|----------------|------------------|-------------|
| "Real-time UI updates via Datastar SSE" | SSE is unidirectional; input needs separate endpoints | Design needs both SSE stream endpoint AND input POST endpoint |
| "Arrow key input sent to server" | `data-on:keydown` works on focused elements | May need `tabindex` or body-level listener; test early |
| Single `main.rs` | Game logic + rendering + SSE may be substantial | Start single-file, split if needed |

---

## Critical Areas

### SSE Stream + Game Loop Integration

**Why it's critical:** The core of the app — how the game tick loop pushes state to the browser

**Why it's easy to miss:** Multiple async concerns: tick timing, SSE stream lifecycle, state locking

**What to watch for:** Clean separation between tick logic and SSE event generation; ensure mutex lock isn't held across await points

### Maud + Datastar Attribute Compatibility

**Why it's critical:** If maud can't render Datastar's colon attributes correctly, the whole approach breaks

**Why it's easy to miss:** Seems simple but colon in attribute names is unusual

**What to watch for:** Test `data-on:keydown`, `data-signals`, etc. in maud early

---

## Synthesis

### Recommended Approaches

#### Game Loop Architecture

| Approach | Pros | Cons | Best When |
|----------|------|------|-----------|
| Server-push SSE (tokio task ticks, pushes via channel) | Clean, server-authoritative, smooth | More complex setup, per-session management | Real-time feel matters |
| Client-poll interval (`data-on-interval`) | Simpler, no background tasks | Latency, HTTP overhead per tick | Simplicity matters most |

**Initial recommendation:** Server-push SSE. It's the more "Datastar-native" pattern and gives better learning value.

#### Board Rendering

| Approach | Pros | Cons | Best When |
|----------|------|------|-----------|
| Full board re-render each tick via maud | Simple, Datastar handles diffing | More data per event | Board is small (20x20 = 400 cells) |
| Incremental cell updates | Less data per event | Complex change tracking | Large boards |

**Initial recommendation:** Full board re-render. For a 20x20 grid, it's trivially small and much simpler.

### Key References

| Reference | Type | Why It's Useful |
|-----------|------|-----------------|
| [datastar-rust GitHub](https://github.com/starfederation/datastar-rust) | Code | Official SDK, Axum examples |
| [Datastar docs](https://data-star.dev/) | Docs | Client-side attributes, SSE format |
| [Datastar SSE Events](https://data-star.dev/reference/sse_events) | Docs | Event format specification |
| [Datastar Attribute Plugins](https://data-star.dev/reference/attribute_plugins) | Docs | `data-on:*`, `data-signals`, etc. |
| [Maud book](https://maud.lambda.xyz/) | Docs | Template syntax, Axum integration |

---

## Research Log

| Date | Activity | Outcome |
|------|----------|---------|
| 2026-03-16 | External research: Datastar + maud + Axum ecosystem | Found official crate, documented SSE patterns, CDN URL, pitfalls |
| 2026-03-16 | Internal research: Reference project patterns | Documented reusable patterns (service trait, Arc state, parking_lot) |
| 2026-03-16 | Synthesis | Recommended server-push SSE with full board re-render |
