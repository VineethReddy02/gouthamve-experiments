# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is an experimental repository for learning Apache Arrow, Parquet, Vortex, and DataFusion while learning Rust. The project compares query performance across three approaches: ClickHouse, DataFusion with Parquet, and DataFusion with Vortex.

## Key Technologies

- **DataFusion 50**: SQL query engine and DataFrame library built on Apache Arrow
- **Vortex 0.54**: Next-generation compressed columnar format (successor to Parquet)
- **Apache Arrow 56**: In-memory columnar data format
- **Parquet**: Columnar storage file format
- **ClickHouse**: Column-oriented OLAP database
- **Rust**: Primary programming language

## Development Commands

Since this is a Rust project with multiple binaries:

```bash
# Download dataset
make download

# Build the project
cargo build --release

# Convert Parquet to Vortex
cargo run --release --bin convert -- -i data/yellow_tripdata_2024-01.parquet

# Run benchmark queries (choose format: parquet, vortex, or both)
cargo run --release --bin run-queries -- --format parquet
cargo run --release --bin run-queries -- --format vortex
cargo run --release --bin run-queries -- --format both

# Run tests
cargo test

# Format code
cargo fmt

# Run linter
cargo clippy
```

## Current Experiment: ClickHouse vs DataFusion (Parquet) vs DataFusion (Vortex)

This repository contains a three-way performance comparison using the NYC Taxi dataset.

### Dataset
- **Source**: NYC TLC Trip Record Data (Yellow Taxi)
- **Files**:
  - `data/yellow_tripdata_2024-01.parquet` (48MB)
  - `data/yellow_tripdata_2024-02.parquet` (48MB)
  - `data/yellow_tripdata_2024-01.vortex` (45MB uncompressed)
  - `data/yellow_tripdata_2024-02.vortex` (50MB uncompressed)
- **Records**: ~6 million taxi trips from Jan-Feb 2024
- **Schema**: 19 columns including timestamps, location IDs, fares, surcharges

### Project Structure

```
src/
├── lib.rs                # Shared error types and utilities
└── bin/
    ├── convert.rs        # Parquet → Vortex conversion binary
    └── run-queries.rs    # Benchmark runner (supports parquet/vortex/both)
```

### ClickHouse Setup
```bash
# Start ClickHouse (auto-loads parquet files)
docker-compose up -d

# Access ClickHouse client
docker exec -it clickhouse_nyc_taxi clickhouse-client

# Run all queries
docker exec -it clickhouse_nyc_taxi clickhouse-client --multiquery < queries.sql
```

The ClickHouse configuration:
- Uses MergeTree engine for efficient columnar storage
- Data is ordered by (tpep_pickup_datetime, VendorID) for time-series queries
- Auto-loads parquet files on startup via `clickhouse/init.sql`

### DataFusion Setup

#### Parquet to Vortex Conversion

```bash
cargo run --release --bin convert -- -i data/yellow_tripdata_2024-01.parquet [--verbose]
```

The converter:
- Reads Parquet files using Arrow's ParquetRecordBatchReader
- Converts Arrow RecordBatches to Vortex arrays (zero-copy)
- Writes uncompressed Vortex files
- Conversion speed: ~3 million rows/second (~1 second per file)
- Reports timing and file size comparison

#### Running Benchmarks

```bash
# Run on Parquet files
cargo run --release --bin run-queries -- --format parquet

# Run on Vortex files
cargo run --release --bin run-queries -- --format vortex

# Run on both and compare
cargo run --release --bin run-queries -- --format both
```

The benchmark runner:
1. Loads both Jan and Feb 2024 files as a single table (`nyc_taxi`)
2. Executes 5 analytics queries
3. Times each query execution
4. Displays results in formatted tables
5. Reports total setup time

### Benchmark Queries

The experiment includes 5 analytics queries (defined in `queries.sql` for ClickHouse and `src/bin/run-queries.rs` for DataFusion):

1. **Total trip count**: Simple aggregation baseline
2. **Average fare by hour**: Time-based grouping and aggregation using EXTRACT(HOUR FROM ...)
3. **Top 10 pickup locations**: Heavy grouping with sorting
4. **Tip analysis by passenger count and payment type**: Multi-dimensional grouping
5. **Distance bucket analysis**: Range bucketing with aggregations and duration calculation using EXTRACT(EPOCH FROM ...)

**Important**: Some column names in the dataset are mixed-case (e.g., `PULocationID`, `DOLocationID`, `VendorID`, `RatecodeID`, `Airport_fee`). In DataFusion SQL, these must be quoted with double quotes:
- Correct: `SELECT "PULocationID" FROM nyc_taxi`
- Incorrect: `SELECT PULocationID FROM nyc_taxi` (will fail with "No field named pulocationid")

### Comparing Results

When comparing ClickHouse vs DataFusion (Parquet) vs DataFusion (Vortex):
- **Query execution time**: Each system reports timing per query
- **Data loading time**: DataFusion reports setup time, ClickHouse loads on startup
- **File sizes**: Parquet (~48MB) vs Vortex uncompressed (~45-50MB)
- **Memory usage**: Monitor with `docker stats` for ClickHouse, system monitor for DataFusion
- **Conversion overhead**: Parquet → Vortex is ~1 second per file
- **Ease of use**: Setup complexity, SQL compatibility, debugging experience

### About Vortex

Vortex is a next-generation columnar format designed as a Parquet successor:
- **100-200x faster** random access reads than Parquet
- **2-10x faster** scans than Parquet
- **Zero-copy** integration with Apache Arrow
- **Cascading compression** with lightweight encodings (FastLanes, FSST, ALP, etc.)
- **Incubation Stage** project at LFAI&Data (Linux Foundation)
- File format is **stable** as of version 0.36.0

## Project Context

This is a learning-focused repository where the developer is simultaneously learning:
1. The DataFusion query engine and its architecture
2. Vortex columnar format and its performance characteristics
3. Apache Arrow's columnar memory format
4. Parquet file format and integration
5. Rust programming language
6. ClickHouse's columnar database capabilities

When working in this codebase, explanations of DataFusion concepts, Vortex architecture, Arrow memory layout, ClickHouse optimization strategies, and Rust idioms are valuable since this is an educational project.

## Common Issues

### Column Name Case Sensitivity
DataFusion requires mixed-case column names to be quoted. Always use double quotes for columns like `"PULocationID"`, `"DOLocationID"`, `"VendorID"`, etc.

### Vortex File Loading
Use `datafusion::datasource::listing::ListingTable` with `VortexFormat` to register Vortex files. The files must be accessed via absolute paths (`std::fs::canonicalize`).

### Build Times
Release builds with LTO enabled (in `Cargo.toml`) take 10+ minutes but produce highly optimized binaries. Use `cargo build --release` for benchmarking, `cargo build` for development.
