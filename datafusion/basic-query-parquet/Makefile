.PHONY: download clean

# Default target: download all files
download: data/yellow_tripdata_2024-01.parquet data/yellow_tripdata_2024-02.parquet

# Create data directory
data:
	mkdir -p data

# Download January 2024 NYC Taxi data
data/yellow_tripdata_2024-01.parquet: data
	@echo "Downloading yellow_tripdata_2024-01.parquet..."
	curl -L -o $@ https://d37ci6vzurychx.cloudfront.net/trip-data/yellow_tripdata_2024-01.parquet
	@echo "Download complete: $@"

# Download February 2024 NYC Taxi data
data/yellow_tripdata_2024-02.parquet: data
	@echo "Downloading yellow_tripdata_2024-02.parquet..."
	curl -L -o $@ https://d37ci6vzurychx.cloudfront.net/trip-data/yellow_tripdata_2024-02.parquet
	@echo "Download complete: $@"

# Clean up downloaded data
clean:
	@echo "Removing data directory..."
	rm -rf data
	@echo "Clean complete"
