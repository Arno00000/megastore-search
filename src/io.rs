//! Módulo de entrada/saída (persistência em JSONL)

use crate::model::Product;
use anyhow::Result;
use std::{
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write},
};

/// Carrega produtos de um arquivo JSONL (um produto por linha)
pub fn load_jsonl(path: &str) -> Result<Vec<Product>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut products = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let p: Product = serde_json::from_str(&line)?;
        products.push(p);
    }
    Ok(products)
}

/// Salva produtos em um arquivo JSONL
pub fn save_jsonl(path: &str, products: &[Product]) -> Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);

    for p in products {
        let line = serde_json::to_string(p)?;
        writeln!(writer, "{}", line)?;
    }
    Ok(())
}
