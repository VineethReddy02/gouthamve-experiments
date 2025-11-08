fn main() {
    eprintln!("Parquet to Vortex conversion tool");
    eprintln!();
    eprintln!("The easiest way to convert Parquet to Vortex is using the vortex CLI:");
    eprintln!();
    eprintln!("Installation:");
    eprintln!("  cargo install vortex-cli");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  vortex compress data/yellow_tripdata_2024-01.parquet data/yellow_tripdata_2024-01.vortex");
    eprintln!();
    eprintln!("For programmatic conversion in Rust, please refer to:");
    eprintln!("  https://github.com/spiraldb/vortex/tree/main/examples");
    std::process::exit(1);
}
