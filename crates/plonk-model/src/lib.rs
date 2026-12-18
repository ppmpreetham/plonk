mod cli;
mod client;
pub mod config;
mod error;
mod list;
mod opencode;
mod provider;
mod route;
mod service;
mod t3;
mod wire;

pub use client::Model;
pub use error::ModelError;
pub use list::models;
pub use provider::{PROVIDERS, Provider, Wire};
pub use route::{Route, detect};
pub use t3::{origin as t3_origin, sign_in as t3_sign_in};
