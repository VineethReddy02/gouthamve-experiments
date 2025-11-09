use anyhow::{Context, Result};
use arrow_array::RecordBatchReader;
use clap::Parser;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use std::fs::File;
use std::path::PathBuf;
use std::time::Instant;
use vortex_array::arrow::FromArrowArray;
use vortex_array::ArrayRef;
use vortex_dtype::arrow::FromArrowType;
use vortex_dtype::DType;
use vortex_file::VortexWriteOptions;

#[derive(Parser, Debug)]
#[command(name = "convert")]
#[command(about = "Convert Parquet files to Vortex format", long_about = None)]
struct Args {
    /// Input Parquet file path
    #[arg(short, long)]
    input: PathBuf,

    /// Output Vortex file path (optional, defaults to input with .vortex extension)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Determine output path
    let output_path = args.output.unwrap_or_else(|| {
        let mut path = args.input.clone();
        path.set_extension("vortex");
        path
    });

    println!("Converting Parquet to Vortex format");
    println!("  Input:  {}", args.input.display());
    println!("  Output: {}", output_path.display());
    println!();

    let start = Instant::now();

    // Step 1: Read Parquet file
    if args.verbose {
        println!("Reading Parquet file...");
    }
    let file = File::open(&args.input)
        .with_context(|| format!("Failed to open input file: {}", args.input.display()))?;

    let reader = ParquetRecordBatchReaderBuilder::try_new(file)
        .with_context(|| "Failed to create Parquet reader")?
        .build()
        .with_context(|| "Failed to build Parquet reader")?;

    let schema = reader.schema();
    if args.verbose {
        println!("Schema: {:?}", schema);
        println!();
    }

    // Step 2: Convert Arrow RecordBatches to Vortex arrays
    if args.verbose {
        println!("Converting Arrow RecordBatches to Vortex arrays...");
    }

    let mut vortex_chunks = Vec::new();
    let mut total_rows = 0;
    let mut batch_count = 0;

    for batch_result in reader {
        let batch = batch_result.with_context(|| "Failed to read RecordBatch")?;
        let num_rows = batch.num_rows();
        total_rows += num_rows;
        batch_count += 1;

        if args.verbose && batch_count % 100 == 0 {
            println!("  Processed {} batches, {} rows...", batch_count, total_rows);
        }

        // Convert Arrow RecordBatch to Vortex Array
        let vortex_array: ArrayRef = ArrayRef::from_arrow(&batch, false);

        vortex_chunks.push(vortex_array);
    }

    println!(
        "Converted {} batches ({} rows) in {:.2}s",
        batch_count,
        total_rows,
        start.elapsed().as_secs_f64()
    );

    // Step 3: Create ChunkedArray from all batches
    if args.verbose {
        println!("Creating chunked array...");
    }

    let chunked_array = vortex::arrays::ChunkedArray::try_new(
        vortex_chunks,
        DType::from_arrow(schema.as_ref()),
    )
    .map_err(|e| anyhow::anyhow!("Failed to create ChunkedArray: {:?}", e))?;

    // Step 4: Write to Vortex file (uncompressed)
    if args.verbose {
        println!("Writing Vortex file...");
    }
    let write_start = Instant::now();

    let output_file = tokio::fs::File::create(&output_path)
        .await
        .with_context(|| format!("Failed to create output file: {}", output_path.display()))?;

    use vortex_array::stream::ArrayStream;
    use vortex_array::stream::ArrayStreamAdapter;
    use futures::stream;

    let array_stream = ArrayStreamAdapter::new(
        chunked_array.dtype().clone(),
        stream::iter(vec![Ok(chunked_array.into())]),
    );

    VortexWriteOptions::default()
        .write(output_file, array_stream)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to write Vortex file: {:?}", e))?;

    println!(
        "Write completed in {:.2}s",
        write_start.elapsed().as_secs_f64()
    );

    // Summary
    println!();
    println!("Conversion completed successfully!");
    println!("  Total time: {:.2}s", start.elapsed().as_secs_f64());

    // Show file sizes
    let input_size = std::fs::metadata(&args.input)?.len();
    let output_size = std::fs::metadata(&output_path)?.len();

    println!("  Input size:  {:.2} MB", input_size as f64 / 1_048_576.0);
    println!("  Output size: {:.2} MB (uncompressed)", output_size as f64 / 1_048_576.0);
    println!(
        "  Size ratio:  {:.1}%",
        (output_size as f64 / input_size as f64) * 100.0
    );

    Ok(())
}
