# DataFusion Experiments

The Apache Arrow, Parquet and DataFusion ecosystem has caught my eye. I don't fully understand it and I don't know rust.
So this is me playing around DataFusion and learning Rust on the way.

## Current Experiment: ClickHouse vs DataFusion Performance

This experiment compares query performance between ClickHouse (a popular OLAP database) and DataFusion (an in-process query engine) using the NYC Taxi dataset.

### Quick Start

#### 1. Run ClickHouse Benchmark

```bash
# Start ClickHouse (will auto-load parquet data)
docker-compose up -d

# Wait for initialization to complete (~30 seconds)
docker logs -f clickhouse_nyc_taxi

# Run queries interactively
docker exec -it clickhouse_nyc_taxi clickhouse-client

# Inside the client, you can run queries like:
# SELECT COUNT(*) FROM nyc_taxi;
```

#### 2. Run DataFusion Benchmark (Parquet)

```bash
# Build and run in release mode for accurate performance
cargo run --release

# The program will execute all 5 benchmark queries on Parquet files
# and display results with timing information
```

#### 3. Run Vortex Benchmark (Coming Soon)

[Vortex](https://vortex.dev/) is a next-generation compressed columnar format designed for better compression and performance than Parquet.

**Status**: Vortex integration is in progress. The project currently uses Vortex 0.22 with DataFusion 44, and the conversion utilities are being implemented to match the 0.22 API.

Once complete, you'll be able to:
```bash
# Convert Parquet files to Vortex format
cargo run --release --bin convert data/yellow_tripdata_2024-01.parquet data/yellow_tripdata_2024-01.vortex

# Run the same queries on Vortex files
cargo run --release -- --vortex
```

### Dataset

- **Source**: [NYC TLC Trip Record Data](https://www.nyc.gov/site/tlc/about/tlc-trip-record-data.page)
- **Files**:
  - `data/yellow_tripdata_2024-01.parquet` (48MB)
  - `data/yellow_tripdata_2024-02.parquet` (48MB)
- **Records**: ~5.8 million taxi trips from Jan-Feb 2024

### Benchmark Queries

1. **Total trip count**: `SELECT COUNT(*) FROM nyc_taxi`
2. **Average fare by hour**: Hourly aggregation of fares and distances
3. **Top 10 pickup locations**: Find busiest pickup points
4. **Tip analysis**: Multi-dimensional analysis by passenger count and payment type
5. **Distance buckets**: Fare analysis across different distance ranges

See `queries.sql` for full query definitions.

### Project Structure

```
.
├── data/                          # Parquet and Vortex data files
├── clickhouse/
│   └── init.sql                   # ClickHouse table creation and data loading
├── src/
│   ├── main.rs                    # DataFusion benchmark (supports Parquet & Vortex)
│   ├── lib.rs                     # Library exports
│   ├── convert.rs                 # Parquet to Vortex conversion module
│   └── bin/
│       └── convert.rs             # Conversion binary
├── docker-compose.yml             # ClickHouse setup
├── queries.sql                    # Benchmark queries for ClickHouse
└── Cargo.toml                     # Rust dependencies
```

### Technologies

- **DataFusion**: Rust-based in-process SQL query engine
- **ClickHouse**: Column-oriented OLAP database
- **Vortex**: Next-generation compressed columnar format
- **Apache Arrow**: Columnar in-memory data format
- **Parquet**: Columnar storage file format
- **Rust**: Systems programming language

### Results & Observations

Run all three benchmarks and compare:
- **Query execution times**: ClickHouse vs DataFusion (Parquet) vs DataFusion (Vortex)
- **File sizes**: Compare compression ratios between Parquet and Vortex
- **Memory usage**: `docker stats` for ClickHouse, system monitor for DataFusion
- **Loading times**: How fast each format loads into memory
- **Ease of setup and debugging**
- **SQL dialect compatibility**

This is a learning project, so detailed notes on performance differences are welcome!
