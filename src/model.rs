//! Definição do modelo de dados (Product)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Estrutura principal de produto
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub brand: Option<String>,
    pub category: Option<String>,
    pub tags: Vec<String>,
    pub price: Option<f64>,
    pub attrs: HashMap<String, String>,
}

impl Product {
    /// Cria um novo produto
    pub fn new(id: u64, name: String) -> Self {
        Self {
            id,
            name,
            brand: None,
            category: None,
            tags: vec![],
            price: None,
            attrs: HashMap::new(),
        }
    }
}
