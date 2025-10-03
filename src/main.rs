use itertools::Itertools;
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::process;
use flate2::Compression;
use flate2::write::GzEncoder;
use indicatif::{ProgressBar, ProgressStyle};

fn read_genes_from_file(filename: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(filename)?;
    
    let genes: Vec<String> = contents
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty()) // Filter out empty lines
        .collect();
    
    Ok(genes)
}

fn main() {
    // Get filename from command line arguments
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 3 {
        eprintln!("Usage: {} <gene_file> <output_csv.gz>", args[0]);
        eprintln!("The gene file should contain one gene name per line.");
        eprintln!("The output CSV will be gzip compressed and contain all gene combinations.");
        process::exit(1);
    }
    
    let input_filename = &args[1];
    let output_filename = &args[2];
    
    // Read genes from file
    let genes = match read_genes_from_file(input_filename) {
        Ok(genes) => genes,
        Err(e) => {
            eprintln!("Error reading gene file '{}': {}", input_filename, e);
            process::exit(1);
        }
    };
    
    if genes.is_empty() {
        eprintln!("No genes found in file '{}'", input_filename);
        process::exit(1);
    }
    
    println!("Read {} genes from file '{}'", genes.len(), input_filename);
    
    // Calculate theoretical number of combinations using C(n,2) = n(n-1)/2
    let n = genes.len() as u64;
    let theoretical_combinations = n * (n - 1) / 2;
    println!("Theoretical number of combinations: {}", theoretical_combinations);

    // Create output file and gzip encoder
    let output_file = match File::create(output_filename) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error creating output file '{}': {}", output_filename, e);
            process::exit(1);
        }
    };
    
    // Create gzip encoder with default compression level
    let gz_encoder = GzEncoder::new(output_file, Compression::default());
    let mut writer = BufWriter::new(gz_encoder);

    // Create progress bar
    let pb = ProgressBar::new(theoretical_combinations);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] ETA: [{eta}] {wide_bar:.cyan/blue} {msg}")
            .unwrap()
            .progress_chars("##-")
    );
    pb.set_message("combining...");

    // Generate combinations and write directly to CSV
    let mut combination_count = 0;
    for combination in genes.iter().combinations(2) {
        if let Err(e) = writeln!(writer, "{},{}", combination[0], combination[1]) {
            eprintln!("Error writing to output file: {}", e);
            process::exit(1);
        }
        combination_count += 1;
        // Update progress bar every 10000 combinations for better performance
        
        if combination_count % 10000 == 0 {
            pb.set_position(combination_count);
        }
    }

    // Finish progress bar
    pb.finish_with_message("All combinations processed!");
    println!();
    
    // Ensure all data is written and finish gzip compression
    if let Err(e) = writer.flush() {
        eprintln!("Error flushing output file: {}", e);
        process::exit(1);
    }
    
    // Get the inner GzEncoder and finish compression
    let gz_encoder = writer.into_inner().map_err(|e| {
        eprintln!("Error getting gzip encoder: {}", e);
        process::exit(1);
    }).unwrap();
    
    if let Err(e) = gz_encoder.finish() {
        eprintln!("Error finishing gzip compression: {}", e);
        process::exit(1);
    }

    println!("Generated {} gene combinations and saved to compressed file '{}'", combination_count, output_filename);
}
