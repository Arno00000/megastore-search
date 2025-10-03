//! CLI principal do projeto MegaStore Search
//!
//! Este binário implementa uma interface de linha de comando (CLI)
//! para gerenciar produtos em um catálogo com persistência em JSONL.
//!
//! Comandos disponíveis:
//! - `add`    → adiciona novo produto
//! - `update` → atualiza um produto existente
//! - `list`   → lista produtos cadastrados
//! - `search` → busca produtos com filtros e ordenação
//!
//! Os produtos são armazenados em `data/products.jsonl`.
//! Cada linha do arquivo representa um produto em formato JSON.

use clap::{Parser, Subcommand};
use megastore_search::{
    model::Product,
    search::{SearchEngine, SortMode},
    io::{load_jsonl, save_jsonl},
};
use std::path::Path;

const DATA_FILE: &str = "data/products.jsonl";

/// Estrutura principal da CLI
#[derive(Parser)]
#[command(name = "megastore")]
#[command(about = "Motor de busca e cadastro de produtos em Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

/// Subcomandos da CLI
#[derive(Subcommand)]
enum Commands {
    /// Adiciona um produto novo
    Add {
        #[arg(long)]
        name: String,
        #[arg(long)]
        brand: Option<String>,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        price: Option<f64>,
    },

    /// Atualiza um produto existente
    Update {
        #[arg(long)]
        id: u64,
        #[arg(long)]
        price: Option<f64>,
    },

    /// Lista produtos cadastrados
    List {
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },

    /// Busca produtos com filtros
    Search {
        #[arg(short, long)]
        q: Option<String>,
        #[arg(long, default_value = "relevance")]
        sort: String,
    },
}

fn main() {
    let cli = Cli::parse();

    // Criamos o motor de busca
    let mut engine = SearchEngine::default();

    // ===========================
    // Carrega produtos do arquivo
    // ===========================
    if Path::new(DATA_FILE).exists() {
        if let Ok(products) = load_jsonl(DATA_FILE) {
            for p in products {
                engine.add(p);
            }
        }
    }

    // ===========================
    // Executa o comando da CLI
    // ===========================
    match cli.command {
        // -----------------------
        // ADD → adiciona produto
        // -----------------------
        Commands::Add { name, brand, category, price } => {
            // Gera um novo ID (último + 1 ou 1 se vazio)
            let next_id = engine.products.keys().max().map(|id| id + 1).unwrap_or(1);

            let mut p = Product::new(next_id, name);
            p.brand = brand;
            p.category = category;
            p.price = price;

            engine.add(p);
            println!("✅ Produto adicionado com sucesso!");
        }

        // -----------------------
        // UPDATE → atualiza produto
        // -----------------------
        Commands::Update { id, price } => {
            if let Some(prod) = engine.products.get_mut(&id) {
                if let Some(new_price) = price {
                    prod.price = Some(new_price);
                    println!("✅ Produto {} atualizado: novo preço = {}", id, new_price);
                }
            } else {
                println!("⚠️ Produto com ID {} não encontrado!", id);
            }
        }

        // -----------------------
        // LIST → lista produtos
        // -----------------------
        Commands::List { limit } => {
            println!("📋 Listando até {} produtos:", limit);
            for p in engine.products.values().take(limit) {
                println!("- [{}] {} ({:?}) R${:?}", p.id, p.name, p.brand, p.price);
            }
        }

        // -----------------------
        // SEARCH → busca produtos
        // -----------------------
        Commands::Search { q, sort } => {
            let sort_mode = match sort.as_str() {
                "price_asc" => SortMode::PriceAsc,
                "price_desc" => SortMode::PriceDesc,
                _ => SortMode::Relevance,
            };

            let result = engine.search(q.as_deref(), sort_mode);

            println!("🔎 Resultados da busca:");
            for p in result.products.iter().take(10) {
                println!("- [{}] {} (R${:?})", p.id, p.name, p.price);
            }
        }
    }

    // ===========================
    // Salva catálogo atualizado
    // ===========================
    let all: Vec<_> = engine.products.values().cloned().collect();
    if let Err(e) = save_jsonl(DATA_FILE, &all) {
        eprintln!("⚠️ Erro ao salvar dados: {}", e);
    }
}
