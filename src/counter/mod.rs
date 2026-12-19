// `repository` is intentionally private to the `counter` domain.
// Other domains can only interact with `counter` via `service` (never `repository`).
mod repository;

pub mod service;
pub mod view;
