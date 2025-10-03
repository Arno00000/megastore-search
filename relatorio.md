# Relatório Técnico — MegaStore Search

## 1. Introdução
Com o crescimento do comércio eletrônico, sistemas de busca em catálogos extensos se tornaram essenciais para proporcionar uma boa experiência ao usuário. Em catálogos com milhões de produtos, a busca deve ser rápida, relevante e escalável. Sistemas lentos ou com baixa precisão comprometem a taxa de conversão e a satisfação dos clientes.  

Este trabalho apresenta o **MegaStore Search**, um sistema acadêmico desenvolvido em Rust com o objetivo de implementar um motor de busca otimizado para catálogos de e-commerce. O sistema foi concebido para oferecer desempenho, clareza arquitetural e escalabilidade, além de demonstrar o uso de algoritmos e estruturas de dados eficientes em Rust.

## 2. Objetivos
- Implementar um sistema de busca eficiente para catálogos de produtos.  
- Disponibilizar uma interface de linha de comando (CLI) com os comandos:  
  - `add`: cadastro de produtos  
  - `update`: atualização de produtos  
  - `list`: listagem do catálogo  
  - `search`: busca de produtos com filtros  
- Permitir ordenação (relevância, preço crescente e decrescente).  
- Implementar persistência em JSONL para manter os dados entre execuções.  
- Avaliar desempenho e escalabilidade do sistema.  

## 3. Arquitetura do Sistema
O sistema é modular e organizado da seguinte forma:  
- **model**: definição da estrutura de dados `Product`.  
- **index**: construção e manutenção de índices invertidos para nome, marca, categoria, tags e atributos.  
- **search**: motor de busca, que aplica filtros, ordenação e paginação.  
- **io**: módulo de entrada e saída, responsável por leitura e escrita de arquivos JSONL.  
- **main**: interface de linha de comando, baseada na biblioteca `clap`.  

### Fluxo de Busca
1. Tokenização da consulta.  
2. Recuperação de candidatos nos índices.  
3. Interseção dos conjuntos de resultados.  
4. Aplicação de filtros adicionais (preço e atributos).  
5. Ordenação por relevância ou preço.  
6. Paginação dos resultados.  

## 4. Algoritmos e Estruturas de Dados
- **Índices invertidos** implementados com `HashMap<String, HashSet<ProductId>>`.  
- **Interseção de conjuntos** para combinar filtros múltiplos.  
- **Ordenação** por relevância (match lexical simples) ou por preço (crescente/decrescente).  
- **Persistência em JSONL**, formato que garante compatibilidade e facilidade de análise.  

## 5. Funcionalidades Implementadas
- **Cadastro** de produtos com atributos livres.  
- **Atualização** de preço e atributos de produtos.  
- **Listagem** com paginação configurável.  
- **Busca** por nome, marca, categoria, tags e atributos, com ordenação e paginação.  

## 6. Testes e Resultados
Foram implementados testes unitários para garantir a consistência do sistema:  
- Cadastro e listagem de produtos.  
- Busca por texto simples (ex.: "iPhone").  
- Ordenação por preço ascendente e descendente.  
- Atualização de atributos e preços.  

### Resultados obtidos
- O sistema apresentou baixa latência em catálogos de amostra.  
- A estrutura de índices hash mostrou-se adequada para consultas rápidas.  
- A persistência em JSONL garantiu reprodutibilidade entre execuções.  

## 7. Considerações sobre Desempenho e Escalabilidade
- **Desempenho**: os testes demonstraram tempo de resposta consistente, mesmo com várias operações consecutivas.  
- **Escalabilidade**: a estrutura de índices permite expansão para milhões de produtos.  
- **Paralelismo**: a utilização da crate `rayon` possibilita buscas e filtros em paralelo, aumentando a eficiência.  

## 8. Conclusão
O MegaStore Search alcançou os objetivos propostos, mostrando que é possível construir em Rust um sistema de busca eficiente, modular e escalável. O projeto é uma base sólida para estudos sobre busca em catálogos, podendo evoluir para incluir:  
- Ranking de relevância avançado (BM25).  
- Fuzzy search (busca tolerante a erros de digitação).  
- API HTTP (Axum) para disponibilizar a busca como serviço web.  
- Persistência binária para reduzir tempo de carregamento.  

## 9. Referências
- BLANDY, Jim; ORENDORFF, Jason. *Programming Rust: Fast, Safe Systems Development*. O'Reilly Media, 2021.  
- KLARER, Willi. *Data Structures and Algorithms in Rust*. Independently Published, 2022.  
- Documentação oficial da linguagem Rust. Disponível em: <https://doc.rust-lang.org/>.  
- Documentação da crate Clap. Disponível em: <https://docs.rs/clap/>.  
- Documentação da crate Rayon. Disponível em: <https://docs.rs/rayon/>.  
