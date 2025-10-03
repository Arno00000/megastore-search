//! Biblioteca principal do **MegaStore Search**
//!
//! Reexporta módulos centrais:
//! - `model`: definição de `Product`
//! - `index`: índices invertidos
//! - `search`: motor de busca
//! - `io`: entrada/saída em JSONL

pub mod index;
pub mod io;
pub mod model;
pub mod search;
