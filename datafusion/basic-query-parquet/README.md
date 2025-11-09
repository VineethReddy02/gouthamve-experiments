# DataFusion Experiments

The Apache Arrow, Parquet and DataFusion ecosystem has caught my eye. I don't fully understand it and I don't know rust.
So this is me playing around DataFusion and learning Rust on the way.

## Current Experiment: ClickHouse vs DataFusion vs Vortex Performance

This experiment compares query performance between ClickHouse (a popular OLAP database), DataFusion with Parquet files, and DataFusion with Vortex files using the NYC Taxi dataset.

### Quick Start

#### 0. Download Dataset

```bash
# Download both Parquet files
make download
```

This will download:
- `data/yellow_tripdata_2024-01.parquet` (48MB)
- `data/yellow_tripdata_2024-02.parquet` (48MB)

#### 1. Convert Parquet to Vortex

```bash
# Convert both files to Vortex format
cargo run --release --bin convert -- -i data/yellow_tripdata_2024-01.parquet
cargo run --release --bin convert -- -i data/yellow_tripdata_2024-02.parquet
```

This creates:
- `data/yellow_tripdata_2024-01.vortex`
- `data/yellow_tripdata_2024-02.vortex`

Conversion is very fast (~1 second per file, ~3 million rows/sec).

#### 2. Run DataFusion Benchmarks

```bash
# Run queries on Parquet files
cargo run --release --bin run-queries -- --format parquet

# Run queries on Vortex files
cargo run --release --bin run-queries -- --format vortex

# Compare both formats side-by-side
cargo run --release --bin run-queries -- --format both
```

#### 3. Run ClickHouse Benchmark

```bash
# Start ClickHouse (will auto-load parquet data)
docker-compose up -d

# Wait for initialization to complete (~30 seconds)
docker logs -f clickhouse_nyc_taxi

# Run queries from queries.sql
docker exec -it clickhouse_nyc_taxi clickhouse-client --multiquery < queries.sql
```

### Dataset

- **Source**: [NYC TLC Trip Record Data](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page)
- **Files**:
  - `data/yellow_tripdata_2024-01.parquet` (48MB)
  - `data/yellow_tripdata_2024-02.parquet` (48MB)
  - `data/yellow_tripdata_2024-01.vortex` (45MB uncompressed)
  - `data/yellow_tripdata_2024-02.vortex` (50MB uncompressed)
- **Records**: ~6 million taxi trips from Jan-Feb 2024 (combined)
- **Schema**: 19 columns including timestamps, location IDs, fares, and surcharges

### Benchmark Queries

The benchmark includes 5 analytics queries:

1. **Total trip count**: Simple aggregation baseline
2. **Average fare by hour**: Time-based grouping and aggregation
3. **Top 10 pickup locations**: Heavy grouping with sorting
4. **Tip analysis**: Multi-dimensional grouping by passenger count and payment type
5. **Distance bucket analysis**: Range bucketing with aggregations and duration calculation

See `queries.sql` for full query definitions.

### Project Structure

```
.
├── Makefile                       # Download dataset files
├── data/                          # Parquet and Vortex data files (created by make/convert)
├── clickhouse/
│   └── init.sql                   # ClickHouse table creation and data loading
├── src/
│   ├── lib.rs                     # Shared error types and utilities
│   └── bin/
│       ├── convert.rs             # Parquet → Vortex conversion binary
│       └── run-queries.rs         # Benchmark runner (Parquet/Vortex/both)
├── docker-compose.yml             # ClickHouse setup
├── queries.sql                    # Benchmark queries for ClickHouse
├── CLAUDE.md                      # Instructions for Claude Code
└── Cargo.toml                     # Rust dependencies
```

### Technologies

- **DataFusion 50**: Rust-based in-process SQL query engine
- **Vortex 0.54**: Next-generation compressed columnar format (100-200x faster random access than Parquet)
- **ClickHouse**: Column-oriented OLAP database
- **Apache Arrow 56**: Columnar in-memory data format
- **Parquet**: Columnar storage file format
- **Rust**: Systems programming language

### Binaries

#### `convert` - Parquet to Vortex Converter

```bash
cargo run --release --bin convert -- --input <file.parquet> [--output <file.vortex>] [--verbose]
```

Features:
- Zero-copy Arrow → Vortex conversion
- Uncompressed Vortex output (compression can be added)
- Progress reporting and timing
- File size comparison

#### `run-queries` - Benchmark Runner

```bash
cargo run --release --bin run-queries -- --format <parquet|vortex|both> [--data-dir <path>] [--verbose]
```

Features:
- Loads both Jan and Feb 2024 files as single table
- Executes all 5 benchmark queries
- Times each query individually
- Displays results in formatted tables
- Compares formats when using `--format both`

### Results & Observations

Compare the three approaches across:

- **Query execution times**: Which format/engine is fastest for each query type?
- **File sizes**: Parquet (~48MB each) vs Vortex uncompressed (~45-50MB)
- **Data loading time**: How fast does each format load into DataFusion?
- **Memory usage**: `docker stats` for ClickHouse, system monitor for DataFusion
- **Ease of use**: Setup complexity, SQL compatibility, debugging experience
- **Conversion overhead**: Parquet → Vortex conversion is ~1 second per file

### About Vortex

[Vortex](https://vortex.dev/) is a next-generation compressed columnar format designed as a successor to Parquet:

- **100-200x faster** random access reads than Parquet
- **2-10x faster** scans than Parquet
- **Similar compression** to Parquet with zstd
- **Zero-copy** integration with Apache Arrow
- **Cascading compression** with lightweight encodings (FastLanes, FSST, ALP, etc.)
- Now an **Incubation Stage project** at LFAI&Data (Linux Foundation)

This is a learning project to understand the performance characteristics of different columnar formats!
