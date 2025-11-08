# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is an experimental repository for learning Apache Arrow, Parquet, and DataFusion while learning Rust. The project is in early stages and serves as a playground for understanding the DataFusion ecosystem.

## Key Technologies

- **DataFusion**: SQL query engine and DataFrame library built on Apache Arrow
- **Apache Arrow**: In-memory columnar data format
- **Parquet**: Columnar storage file format
- **Rust**: Primary programming language

## Development Commands

Since this is a Rust project using DataFusion, typical commands will include:

```bash
# Build the project
cargo build

# Run the project
cargo run

# Run tests
cargo test

# Run a specific test
cargo test <test_name>

# Check code without building
cargo check

# Format code
cargo fmt

# Run linter
cargo clippy
```

## Current Experiment: ClickHouse vs DataFusion Performance Comparison

This repository contains a performance comparison experiment between ClickHouse and DataFusion using the NYC Taxi dataset.

### Dataset
- **Source**: NYC TLC Trip Record Data (Yellow Taxi)
- **Files**: `data/yellow_tripdata_2024-01.parquet` and `data/yellow_tripdata_2024-02.parquet`
- **Size**: ~48MB per file, containing taxi trip records with fare, location, and time information

### ClickHouse Setup
```bash
# Start ClickHouse
docker-compose up -d

# Access ClickHouse client
docker exec -it clickhouse_nyc_taxi clickhouse-client

# Run queries from queries.sql
docker exec -it clickhouse_nyc_taxi clickhouse-client --multiquery < queries.sql
```

The ClickHouse configuration:
- Uses MergeTree engine for efficient columnar storage
- Data is ordered by (tpep_pickup_datetime, VendorID) for time-series queries
- Auto-loads parquet files on startup via `clickhouse/init.sql`

### DataFusion Setup
```bash
# Run the DataFusion benchmark
cargo run --release

# The program will:
# 1. Load parquet files using DataFusion
# 2. Execute 5 analytics queries
# 3. Display results and timing for each query
```

### Benchmark Queries

The experiment includes 5 analytics queries (defined in `queries.sql` for ClickHouse and `src/main.rs` for DataFusion):

1. **Total trip count**: Simple aggregation baseline
2. **Average fare by hour**: Time-based grouping and aggregation
3. **Top 10 pickup locations**: Heavy grouping with sorting
4. **Tip analysis by passenger count and payment type**: Multi-dimensional grouping
5. **Distance bucket analysis**: Range bucketing with aggregations

### Comparing Results

When comparing ClickHouse vs DataFusion:
- **Query execution time**: Both systems report timing
- **Memory usage**: Monitor with `docker stats` for ClickHouse, system monitor for DataFusion
- **Data loading time**: DataFusion reports parquet loading time
- **Ease of use**: Consider setup complexity, SQL compatibility, and debugging experience

## Project Context

This is a learning-focused repository where the developer is simultaneously learning:
1. The DataFusion query engine and its architecture
2. Apache Arrow's columnar memory format
3. Parquet file format and integration
4. Rust programming language
5. ClickHouse's columnar database capabilities

When working in this codebase, explanations of DataFusion concepts, Arrow memory layout, ClickHouse optimization strategies, and Rust idioms are valuable since this is an educational project.
