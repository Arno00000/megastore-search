//! Índices invertidos e diretos para busca eficiente

use crate::model::Product;
use std::collections::{HashMap, HashSet};

/// Estrutura de índices para busca rápida
pub struct Index {
    pub by_name: HashMap<String, HashSet<u64>>,
    pub by_brand: HashMap<String, HashSet<u64>>,
    pub by_category: HashMap<String, HashSet<u64>>,
    pub by_tag: HashMap<String, HashSet<u64>>,
    pub by_attr: HashMap<(String, String), HashSet<u64>>,
}

impl Index {
    /// Cria um novo índice vazio
    pub fn new() -> Self {
        Self {
            by_name: HashMap::new(),
            by_brand: HashMap::new(),
            by_category: HashMap::new(),
            by_tag: HashMap::new(),
            by_attr: HashMap::new(),
        }
    }

    /// Insere um produto no índice
    pub fn insert(&mut self, product: &Product) {
        // Indexa pelo nome
        self.by_name
            .entry(product.name.to_lowercase())
            .or_default()
            .insert(product.id);

        // Indexa pela marca
        if let Some(b) = &product.brand {
            self.by_brand
                .entry(b.to_lowercase())
                .or_default()
                .insert(product.id);
        }

        // Indexa pela categoria
        if let Some(c) = &product.category {
            self.by_category
                .entry(c.to_lowercase())
                .or_default()
                .insert(product.id);
        }

        // Indexa pelas tags
        for t in &product.tags {
            self.by_tag
                .entry(t.to_lowercase())
                .or_default()
                .insert(product.id);
        }

        // Indexa pelos atributos livres
        for (k, v) in &product.attrs {
            self.by_attr
                .entry((k.to_lowercase(), v.to_lowercase()))
                .or_default()
                .insert(product.id);
        }
    }
}

/// Implementação de `Default` para permitir `Index::default()`
impl Default for Index {
    fn default() -> Self {
        Self::new()
    }
}
