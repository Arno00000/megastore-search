# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

## Descrição do Projeto
O MegaStore Search é um sistema de busca e cadastro de produtos desenvolvido em Rust, com foco em desempenho, escalabilidade e relevância dos resultados. O sistema foi projetado para lidar com catálogos extensos de e-commerce, permitindo consultas rápidas e precisas. Ele fornece uma interface de linha de comando (CLI) que possibilita cadastrar, atualizar, listar e buscar produtos de forma eficiente, com persistência em JSONL para manter os dados salvos entre execuções.

## Tecnologias Utilizadas
- Linguagem: Rust (edition 2021)
- Bibliotecas (crates):
  - clap: interface de linha de comando
  - serde e serde_json: serialização e deserialização de dados
  - rayon: paralelismo em consultas
  - regex e aho-corasick: buscas textuais
  - itertools: extensões para iteradores
  - once_cell: inicialização preguiçosa
  - humantime: formatação de tempo
- Ferramentas de teste:
  - cargo test: testes unitários e de integração
  - criterion: benchmarks de desempenho
  - pretty_assertions: asserts legíveis em testes

## Como Executar o Sistema de Busca
1. Clonar o repositório:
bash
git clone https://github.com/SEU_USUARIO/megastore-search.git
cd megastore-search
Compilar o projeto:

bash

cargo build
Executar a CLI:

bash

cargo run -- <comando>
Exemplo para listar produtos:

bash

cargo run -- list --limit 5
Como Executar os Testes
Rodar todos os testes unitários:

bash

cargo test
Rodar benchmarks de desempenho:

bash

cargo bench
Exemplos de Uso
Listar produtos:

bash

cargo run -- list --limit 5
Saída esperada:


Listando até 5 produtos:
[1] iPhone 15 128GB - Apple - R$ 7399.00
[2] Galaxy S23 - Samsung - R$ 4999.00
[3] PlayStation 5 - Sony - R$ 3999.00
[4] Notebook Dell XPS 13 - Dell - R$ 7200.00
[5] Kindle Paperwhite - Amazon - R$ 650.00
Buscar produto:

bash

cargo run -- search -q iphone
Saída esperada:


Resultados da busca:
[1] iPhone 15 128GB - Apple - R$ 7399.00
Adicionar produto:

bash

cargo run -- add --name "Echo Dot" --brand Amazon --category smarthome --price 399
Saída esperada:


Produto adicionado com sucesso!
Atualizar produto:

bash

cargo run -- update --id 2 --price 4599
Saída esperada:


Produto 2 atualizado: novo preço = 4599
Arquitetura do Sistema
O sistema é dividido em módulos principais:

model: definição da estrutura de produto (Product)

index: construção e manutenção dos índices invertidos

search: motor de busca, com ordenação e filtros

io: leitura e escrita em arquivos JSONL

main: interface de linha de comando (CLI)

Fluxo de busca:

Tokenização da consulta

Recuperação de candidatos nos índices

Interseção dos conjuntos de resultados

Aplicação de filtros (preço, atributos)

Ordenação (relevância ou preço)

Paginação dos resultados

Algoritmos e Estruturas de Dados Utilizados
Índices invertidos com HashMap para nome, marca, categoria, tags e atributos

Interseção de conjuntos para combinar múltiplos filtros

Ordenação por relevância ou preço (crescente/decrescente)

Persistência com JSONL para manter o catálogo entre execuções

Considerações sobre Desempenho e Escalabilidade
O sistema apresenta baixa latência em catálogos de amostra

A utilização de índices hash permite escalabilidade para milhões de produtos

O uso da crate rayon possibilita paralelismo, aumentando a eficiência em consultas de grandes catálogos

Contribuições
Este projeto é acadêmico, mas pode ser expandido colaborativamente. Sugestões de melhorias e pull requests são bem-vindos.