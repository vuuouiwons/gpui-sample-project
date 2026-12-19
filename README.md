# GPUI Counter Sample (A Go Developer's Guide)

A minimal Windows desktop "Hello, World!" counter app built with **Rust** and **[GPUI](https://www.gpui.rs/)** (the GPU-accelerated UI framework behind the Zed editor), structured using GPUI's **View + Component** UI model backed by a decoupled **Service → Repository** domain layer.

This guide is written for junior engineers who **know Go** and are reading **Rust** for the first time.

---

## Quick Start

| Task | Rust (`cargo`) | Go equivalent |
| :--- | :--- | :--- |
| Build the project | `cargo build` | `go build` |
| Build & run the app | `cargo run` | `go run .` |
| Run unit tests | `cargo test` | `go test ./...` |
| Check for compile errors (fast) | `cargo check` | `go vet` / compile check |

Run the app from the project root:

```powershell
cargo run
```

---

## Project Layout & Architecture

```text
gpui-sample-project/
├── Cargo.toml                  # Like go.mod (project metadata & dependencies)
├── Cargo.lock                  # Like go.sum (exact locked dependency versions)
├── src/
│   ├── main.rs                 # App entry point & wiring (like main.go)
│   ├── ui/                     # Reusable stateless UI components (component pattern)
│   │   ├── mod.rs              # Re-exports UI components
│   │   ├── button.rs           # Button + ButtonVariant (click handler, hover/active styles)
│   │   ├── counter_display.rs  # CounterDisplay card for showing the number
│   │   └── header.rs           # Header (title + subtitle)
│   └── counter/                # Counter domain (like a Go package)
│       ├── mod.rs              # Controls what this domain exports publicly
│       ├── view.rs             # Stateful GPUI View (composes UI components & handles input)
│       ├── service.rs          # Business logic (increment, decrement, reset)
│       └── repository.rs       # Data access layer (storage trait + in-memory impl)
└── target/                     # Compiled build artifacts (ignored by git)
```

### Layer Responsibilities

```text
User Click ──► View (GPUI UI / input) ──► Service (business logic) ──► Repository (data access)
```

1. **View** (`src/counter/view.rs`) — Stateful GPUI view (similar to a Next.js page). Composes stateless UI components, handles button clicks, and delegates to `CounterService`. Contains **no business rules** and never touches storage directly.
2. **Service** (`src/counter/service.rs`) — Owns all business logic (`increment`, `decrement`, `reset`, `current_count`) and talks to its own domain's repository.
3. **Repository** (`src/counter/repository.rs`) — Data access layer behind a `CounterRepository` trait (just like a Go `interface`), making it easy to swap in-memory storage for a file, SQLite, or a mock in tests.

### Enforcing the Cross-Domain Rule at Compile Time

> **Rule:** Services across domains only call each other through `service`, never through another domain's `repository`.

In `src/counter/mod.rs`:

```rust
mod repository; // private to the `counter` domain!

pub mod service;
pub mod view;
```

Because `mod repository;` does **not** have `pub`, Rust works like Go's `internal/` package: **no other domain can import `counter::repository`**. If a future `history` domain needs the counter value, it is forced by the compiler to call `counter::service::CounterService`.

---

## Just Enough Rust to Read This Code (Go → Rust)

| Rust | Go equivalent | What it means |
| :--- | :--- | :--- |
| `mod counter;` | `import ".../counter"` | Declares a child module (file or folder with `mod.rs`). |
| `pub` / no `pub` | Uppercase / lowercase identifier | `pub` = exported; omitted = private to the current module. |
| `pub(super)` | Package-internal | Visible only to the parent module (`counter`), hidden from outside domains. |
| `trait CounterRepository` | `type CounterRepository interface` | Defines behavior a type can implement. |
| `Box<dyn CounterRepository>` | `CounterRepository` (interface value) | A heap-allocated interface value (dynamic dispatch). |
| `struct CounterService` | `type CounterService struct` | Defines a data structure. |
| `impl CounterService { ... }` | `func (s *CounterService) ...` | Attaches methods to a struct. |
| `impl Render for CounterView` | Implementing an interface | Rust requires explicit `impl Trait for Type`. |
| `&self` / `&mut self` | Read-only / mutable `(c *T)` receiver | `&self` borrows read-only; `&mut self` allows mutation. |
| `\|a, b\| { ... }` | `func(a, b) { ... }` | Closure (anonymous function). |
| `Some(val)` / `None` | `&val` / `nil` | Rust has no `nil`; optional values use `Option<T>`. |
| `if let Err(err) = ...` | `if err != nil` | Handles an error from a `Result<T, E>`. |
| `..Default::default()` | Omitting struct fields | Fills remaining fields with default/zero values. |
| `#[cfg(test)]` | `*_test.go` | Compiles the test module only during `cargo test`. |
| Missing `;` on the last line | `return ...` | The final expression without `;` is automatically returned. |

---

## GPUI UI Model (Next.js Mental Model)

GPUI does not enforce a folder layout, but its API is built around three UI primitives:

| Next.js | GPUI | In this project |
| :--- | :--- | :--- |
| `components/Button.tsx` (presentational) | **Component** (`#[derive(IntoElement)]` + `RenderOnce`) | `src/ui/` (`Button`, `Header`, `CounterDisplay`) |
| `app/counter/page.tsx` (interactive page) | **View** (`impl Render` + `Entity<T>`) | `src/counter/view.rs` (`CounterView`) |
| Shared store (Zustand / Redux) | **Model / Entity** (`Entity<T>` without `Render`) | *(used when multiple views share state)* |

---

## Testing in Rust (vs. Go)

If you're coming from Go, seeing `#[cfg(test)] mod tests` at the bottom of `src/counter/service.rs` instead of a separate `service_test.rs` file can look surprising—but **inline unit tests are the standard Rust convention**:

| Test Type | Go | Rust |
| :--- | :--- | :--- |
| **Unit tests** (can test private items) | Separate `service_test.go` in the same package | Same file inside `#[cfg(test)] mod tests { ... }` |
| **Integration tests** (public API only) | `package counter_test` | Separate top-level `tests/` folder |

Why Rust puts unit tests in the same file:
- **Private access:** `mod tests` is a child module of `service.rs`, so it can test private helpers and constructors (like `with_repository`) without exposing them as `pub`.
- **Zero binary bloat:** `#[cfg(test)]` strips the entire test module out of `cargo build` / `cargo run`; it only compiles during `cargo test`.

---

## Reading the Code Layer by Layer

### 1. Repository (`src/counter/repository.rs`)

Defines the `CounterRepository` trait (`get` and `set`) and an `InMemoryCounterRepository` implementation holding `count: i32`.

### 2. Service (`src/counter/service.rs`)

`CounterService` holds `repo: Box<dyn CounterRepository>` (dependency injection via trait):

- `CounterService::new()` wires the default in-memory repository internally so callers outside `counter` never need access to `repository`.
- `CounterService::with_repository(...)` is `pub(super)`, allowing unit tests inside `counter` to inject a custom or mock repository.
- Includes a `#[cfg(test)]` unit test verifying `increment`, `decrement`, and `reset` without needing a GUI window.

### 3. UI Components (`src/ui/`)

GPUI's **component pattern** uses `#[derive(IntoElement)]` + `impl RenderOnce` to build stateless, reusable UI widgets (similar to React components or builder structs in Go):

- **`Header`** (`src/ui/header.rs`) — Renders the title and subtitle.
- **`CounterDisplay`** (`src/ui/counter_display.rs`) — Renders the styled numeric display card.
- **`Button`** (`src/ui/button.rs`) — Renders a styled button with `ButtonVariant` (`Success`, `Danger`, `Neutral`), optional fixed width, and an `.on_click(...)` callback.

Components know **nothing** about `CounterService` or `CounterRepository`—they only take props and callbacks.

### 4. View (`src/counter/view.rs`)

`CounterView` holds `service: CounterService` and connects GPUI to the service layer:

- Click handlers (`on_increment`, `on_decrement`, `on_reset`) call `self.service.*()` and then `cx.notify()` to tell GPUI to re-render.
- `impl Render for CounterView` composes `Header`, `CounterDisplay`, and `Button` components cleanly without repeating raw styling.

### 5. Bootstrap (`src/main.rs`)

Starts the Windows GPUI application (`gpui_platform::application()`), sets `QuitMode::LastWindowClosed`, opens a centered `420×320` window, creates `CounterService::new()`, passes it into `CounterView::new(service)`, and spawns a background async task (`cx.spawn(...).detach()`, similar to `go func() { ... }()`) to handle window-open errors.

---

## Try Modifying It Yourself

1. **Change a business rule (Service only)**: In `src/counter/service.rs`, prevent the counter from going below `0` in `decrement()`, then update the unit test and run `cargo test`. Notice you don't have to touch `view.rs` or `repository.rs`.
2. **Add a new action**: Add `pub fn double(&mut self) -> i32` to `CounterService`, then add a `Double` button in `CounterView` that calls `self.service.double()`.
3. **Add a second domain**: Create `src/audit/` with its own private `repository.rs` and public `service.rs`, and have `CounterService` call `AuditService`—never `audit::repository`.
