//! EVM Assembly CLI

use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use evm_asm_assembler::Assembler;
use evm_asm_disassembler::{Disassembler, DisassemblyOptions};
use evm_asm_evm::Fork;

#[derive(Debug, Clone, ValueEnum)]
enum OutputFormat {
    /// Binary format
    Bin,
    /// Hexadecimal format (default)
    Hex,
    /// Hexadecimal with 0x prefix
    HexPrefixed,
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::Hex
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "evmasm",
    version,
    about = "EVM Assembly Tool",
    long_about = "Assembles and disassembles EVM bytecode (geas-compatible)"
)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Assemble EVM assembly source to bytecode
    #[command(alias = "a")]
    Assemble {
        /// Input file to assemble
        input: PathBuf,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Output format
        #[arg(short = 'f', long, default_value = "hex")]
        format: OutputFormat,

        /// Target EVM fork
        #[arg(short = 't', long, default_value = "shanghai")]
        target: String,

        /// Include directories for resolving includes
        #[arg(short = 'I', long = "include")]
        includes: Vec<PathBuf>,

        /// Print label addresses
        #[arg(long)]
        print_labels: bool,

        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },

    /// Disassemble EVM bytecode to assembly
    #[command(alias = "d")]
    Disassemble {
        /// Input file (bytecode) or hex string
        input: String,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Input is raw binary bytecode (not hex)
        #[arg(short, long)]
        binary: bool,

        /// Show program counter
        #[arg(short, long)]
        pc: bool,

        /// Use uppercase opcodes
        #[arg(short, long)]
        uppercase: bool,

        /// Show block separation
        #[arg(short = 's', long)]
        blocks: bool,

        /// Target EVM fork
        #[arg(short = 't', long, default_value = "shanghai")]
        target: String,

        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();

    match args.command {
        Commands::Assemble {
            input,
            output,
            format,
            target,
            includes,
            print_labels,
            verbose,
        } => assemble_command(
            input,
            output,
            format,
            target,
            includes,
            print_labels,
            verbose,
        ),

        Commands::Disassemble {
            input,
            output,
            binary,
            pc,
            uppercase,
            blocks,
            target,
            verbose,
        } => disassemble_command(
            input, output, binary, pc, uppercase, blocks, target, verbose,
        ),
    }
}

fn assemble_command(
    input: PathBuf,
    output: Option<PathBuf>,
    format: OutputFormat,
    target: String,
    includes: Vec<PathBuf>,
    print_labels: bool,
    verbose: bool,
) -> Result<()> {
    // Parse target fork
    let fork =
        Fork::from_str(&target).map_err(|_| anyhow::anyhow!("Invalid target fork: {}", target))?;

    if verbose {
        eprintln!(
            "Assembling {} with target fork: {:?}",
            input.display(),
            fork
        );
    }

    // Create assembler
    let mut assembler = Assembler::new();
    assembler.set_target_fork(fork);

    // Add include paths
    for include_path in &includes {
        assembler.add_include_path(include_path);
    }

    // Also add the directory of the input file as an include path
    if let Some(parent) = input.parent() {
        assembler.add_include_path(parent);
    }

    // Assemble the file
    let bytecode = assembler
        .assemble_file(&input)
        .with_context(|| format!("Failed to assemble {}", input.display()))?;

    if verbose {
        eprintln!("Assembly complete: {} bytes", bytecode.len());
    }

    // Print label addresses if requested
    if print_labels {
        eprintln!("\nLabel addresses:");
        let mut labels: Vec<_> = assembler.label_addresses().iter().collect();
        labels.sort_by_key(|(_, addr)| *addr);
        for (label, address) in labels {
            eprintln!("  {}: 0x{:x}", label, address);
        }
        eprintln!();
    }

    // Format output
    let output_data = match format {
        OutputFormat::Bin => bytecode,
        OutputFormat::Hex => hex::encode(&bytecode).into_bytes(),
        OutputFormat::HexPrefixed => format!("0x{}", hex::encode(&bytecode)).into_bytes(),
    };

    // Write output
    if let Some(output_path) = output {
        fs::write(&output_path, output_data)
            .with_context(|| format!("Failed to write output to {}", output_path.display()))?;
        if verbose {
            eprintln!("Output written to {}", output_path.display());
        }
    } else {
        // Write to stdout
        use std::io::Write;
        std::io::stdout().write_all(&output_data)?;
        // Add newline for text formats
        if !matches!(format, OutputFormat::Bin) {
            println!();
        }
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn disassemble_command(
    input: String,
    output: Option<PathBuf>,
    binary: bool,
    pc: bool,
    uppercase: bool,
    blocks: bool,
    target: String,
    verbose: bool,
) -> Result<()> {
    // Parse target fork
    let fork =
        Fork::from_str(&target).map_err(|_| anyhow::anyhow!("Invalid target fork: {}", target))?;

    if verbose {
        eprintln!("Disassembling with target fork: {:?}", fork);
    }

    // Read bytecode
    let bytecode = if binary {
        // Input is a filename with binary bytecode
        fs::read(&input).with_context(|| format!("Failed to read binary file: {}", input))?
    } else if input.starts_with("0x") || input.chars().all(|c| c.is_ascii_hexdigit()) {
        // Input is a hex string
        let hex_str = input.trim_start_matches("0x");
        hex::decode(hex_str).with_context(|| format!("Invalid hex string: {}", input))?
    } else {
        // Input is a filename with hex content
        let content = fs::read_to_string(&input)
            .with_context(|| format!("Failed to read file: {}", input))?;
        let hex_str = content.trim().trim_start_matches("0x");
        hex::decode(hex_str).with_context(|| format!("Invalid hex in file: {}", input))?
    };

    if verbose {
        eprintln!("Bytecode size: {} bytes", bytecode.len());
    }

    // Create disassembler with options
    let options = DisassemblyOptions {
        show_pc: pc,
        uppercase,
        show_blocks: blocks,
        target_fork: fork,
    };

    let disassembler = Disassembler::with_options(options);

    // Disassemble
    let assembly = disassembler
        .disassemble(&bytecode)
        .context("Failed to disassemble bytecode")?;

    // Write output
    if let Some(output_path) = output {
        fs::write(&output_path, &assembly)
            .with_context(|| format!("Failed to write output to {}", output_path.display()))?;
        if verbose {
            eprintln!("Output written to {}", output_path.display());
        }
    } else {
        // Write to stdout
        print!("{}", assembly);
    }

    Ok(())
}
