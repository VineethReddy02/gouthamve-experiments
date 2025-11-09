-- Create the NYC Taxi table
CREATE TABLE IF NOT EXISTS nyc_taxi (
    VendorID Int32,
    tpep_pickup_datetime DateTime,
    tpep_dropoff_datetime DateTime,
    passenger_count Int32,
    trip_distance Float64,
    RatecodeID Int32,
    store_and_fwd_flag String,
    PULocationID Int32,
    DOLocationID Int32,
    payment_type Int32,
    fare_amount Float64,
    extra Float64,
    mta_tax Float64,
    tip_amount Float64,
    tolls_amount Float64,
    improvement_surcharge Float64,
    total_amount Float64,
    congestion_surcharge Nullable(Float64),
    Airport_fee Nullable(Float64)
) ENGINE = MergeTree()
ORDER BY (tpep_pickup_datetime, VendorID);

-- Load data from parquet files
INSERT INTO nyc_taxi
SELECT * FROM file('/var/lib/clickhouse/user_files/yellow_tripdata_2024-01.parquet', Parquet);

INSERT INTO nyc_taxi
SELECT * FROM file('/var/lib/clickhouse/user_files/yellow_tripdata_2024-02.parquet', Parquet);
