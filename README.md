
# Combn 🧮

A small Rust script for generating all pairwise combinations from a single list of genes and outputting them as a compressed CSV.

## Installation

Make sure you have Rust installed, then clone and build:

```bash
git clone <repository-url>
cd combn
cargo build --release
```

## Usage

```bash
combn <gene_file> <output_csv.gz>
```

### Arguments

- `gene_file`: Text file containing one gene name per line (no header)
- `output_csv.gz`: Output file path for the gzip-compressed CSV

### Example

```bash
# Generate combinations from a gene list
./target/release/combn genes.txt gene_combinations.csv.gz
```

### Input Format 📄

The input file should contain one gene name per line with no header:

```
BRCA1
TP53
EGFR
MYC
KRAS
```

### Output Format 📋

The output is a gzip-compressed CSV file with two columns:

```csv
BRCA1,TP53
BRCA1,EGFR
BRCA1,MYC
BRCA1,KRAS
TP53,EGFR
TP53,MYC
TP53,KRAS
EGFR,MYC
EGFR,KRAS
MYC,KRAS
```

## License 📝

[Add your license here]


