//! Testes automatizados do projeto MegaStore Search
//!
//! Cada função abaixo valida uma parte do motor de busca:
//! - Inserção de produtos
//! - Busca por nome
//! - Ordenação por preço

#[cfg(test)]
mod tests {
    use crate::{
        model::Product,
        search::{SearchEngine, SortMode},
    };

    /// Teste simples: adicionar produtos e verificar se estão no catálogo
    #[test]
    fn add_and_list_products() {
        // Criamos o motor de busca vazio
        let mut engine = SearchEngine::default();

        // Criamos dois produtos
        let p1 = Product::new(1, "iPhone 15".to_string());
        let p2 = Product::new(2, "Galaxy S23".to_string());

        // Adicionamos ao motor
        engine.add(p1.clone());
        engine.add(p2.clone());

        // Verificamos se foram armazenados
        assert_eq!(engine.products.len(), 2);
        assert!(engine.products.get(&1).unwrap().name.contains("iPhone"));
    }

    /// Teste de busca por nome (case insensitive)
    #[test]
    fn search_by_name() {
        let mut engine = SearchEngine::default();

        // Criamos um produto com nome contendo "Dell"
        let mut p = Product::new(1, "Notebook Dell XPS".to_string());
        p.price = Some(7500.0);
        engine.add(p);

        // Buscamos por "dell" (minúsculo)
        let result = engine.search(Some("dell"), SortMode::Relevance);

        // Deve encontrar exatamente 1 produto
        assert_eq!(result.products.len(), 1);
        assert_eq!(result.products[0].name, "Notebook Dell XPS");
    }

    /// Teste de ordenação por preço ascendente e descendente
    #[test]
    fn sort_by_price() {
        let mut engine = SearchEngine::default();

        // Criamos dois produtos: um barato e um caro
        let mut p1 = Product::new(1, "Produto Barato".to_string());
        p1.price = Some(100.0);

        let mut p2 = Product::new(2, "Produto Caro".to_string());
        p2.price = Some(200.0);

        engine.add(p1);
        engine.add(p2);

        // Ordenação ascendente → Produto Barato vem primeiro
        let result_asc = engine.search(None, SortMode::PriceAsc);
        assert_eq!(result_asc.products[0].name, "Produto Barato");

        // Ordenação descendente → Produto Caro vem primeiro
        let result_desc = engine.search(None, SortMode::PriceDesc);
        assert_eq!(result_desc.products[0].name, "Produto Caro");
    }
}
