//! Motor de busca principal

use crate::{index::Index, model::Product};
use std::collections::HashMap;

/// Critério de ordenação da busca
pub enum SortMode {
    Relevance,
    PriceAsc,
    PriceDesc,
}

/// Resultado de uma busca
pub struct SearchResult {
    pub products: Vec<Product>,
    pub facets: HashMap<String, HashMap<String, usize>>,
    // Exemplo: { "brand": { "Apple": 10, "Samsung": 5 } }
}

/// Estrutura principal do motor de busca
pub struct SearchEngine {
    pub index: Index,
    pub products: HashMap<u64, Product>,
}

impl SearchEngine {
    /// Cria um novo motor de busca
    pub fn new() -> Self {
        Self {
            index: Index::new(),
            products: HashMap::new(),
        }
    }

    /// Adiciona um produto ao motor de busca
    pub fn add(&mut self, p: Product) {
        self.index.insert(&p);
        self.products.insert(p.id, p);
    }

    /// Busca produtos por texto + ordenação simples
    pub fn search(&self, q: Option<&str>, sort: SortMode) -> SearchResult {
        let mut results: Vec<Product> = self.products.values().cloned().collect();

        // Filtro por texto no nome
        if let Some(qs) = q {
            results.retain(|p| p.name.to_lowercase().contains(&qs.to_lowercase()));
        }

        // Ordenação
        match sort {
            SortMode::Relevance => {} // por enquanto não faz nada
            SortMode::PriceAsc => results.sort_by(|a, b| {
                a.price
                    .partial_cmp(&b.price)
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
            SortMode::PriceDesc => results.sort_by(|a, b| {
                b.price
                    .partial_cmp(&a.price)
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
        }

        SearchResult {
            products: results,
            facets: HashMap::new(), // TODO: calcular facetas
        }
    }
}

/// Implementação de `Default` para permitir `SearchEngine::default()`
impl Default for SearchEngine {
    fn default() -> Self {
        Self::new()
    }
}
