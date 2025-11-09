-- Query 1: Total trip count
-- Simple aggregation to count all trips in the dataset
SELECT COUNT(*) as total_trips FROM nyc_taxi;

-- Query 2: Average fare by hour of day
-- Time-based analysis showing fare patterns throughout the day
SELECT
    toHour(tpep_pickup_datetime) AS hour,
    COUNT(*) AS trip_count,
    ROUND(AVG(total_amount), 2) AS avg_fare,
    ROUND(AVG(trip_distance), 2) AS avg_distance
FROM nyc_taxi
WHERE total_amount > 0
GROUP BY hour
ORDER BY hour;

-- Query 3: Top 10 pickup locations by trip count
-- Grouping to find the most popular pickup locations
SELECT
    PULocationID AS pickup_location,
    COUNT(*) AS trip_count,
    ROUND(AVG(total_amount), 2) AS avg_fare,
    ROUND(AVG(trip_distance), 2) AS avg_distance
FROM nyc_taxi
GROUP BY PULocationID
ORDER BY trip_count DESC
LIMIT 10;

-- Query 4: Average tip percentage by passenger count and payment type
-- Multi-dimensional analysis of tipping behavior
SELECT
    passenger_count,
    payment_type,
    COUNT(*) AS trip_count,
    ROUND(AVG(tip_amount), 2) AS avg_tip,
    ROUND(AVG(fare_amount), 2) AS avg_fare,
    ROUND(AVG(tip_amount / NULLIF(fare_amount, 0)) * 100, 2) AS avg_tip_percentage
FROM nyc_taxi
WHERE fare_amount > 0 AND passenger_count > 0
GROUP BY passenger_count, payment_type
HAVING trip_count > 100
ORDER BY passenger_count, payment_type;

-- Query 5: Trip distribution and average fare by distance buckets
-- Distance-based analysis to understand pricing patterns
SELECT
    FLOOR(trip_distance) AS distance_bucket,
    COUNT(*) AS trip_count,
    ROUND(AVG(total_amount), 2) AS avg_fare,
    ROUND(AVG(tip_amount), 2) AS avg_tip,
    ROUND(AVG(dateDiff('second', tpep_pickup_datetime, tpep_dropoff_datetime)) / 60, 2) AS avg_duration_minutes
FROM nyc_taxi
WHERE trip_distance > 0 AND trip_distance < 50
  AND total_amount > 0
  AND tpep_dropoff_datetime > tpep_pickup_datetime
GROUP BY distance_bucket
ORDER BY distance_bucket
LIMIT 50;
