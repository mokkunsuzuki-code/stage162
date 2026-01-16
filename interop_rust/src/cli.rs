// MIT License © 2025 Motohiro Suzuki

use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "qsp-interop-stage163")]
pub struct Cli {
    /// path to stage161_vectors.json
    #[arg(long, default_value = "")]
    pub vectors: String,

    /// case index if vectors is list/wrapper
    #[arg(long, default_value_t = 0)]
    pub case_index: u32,

    /// read JSON from stdin instead of --vectors
    #[arg(long, default_value_t = false)]
    pub stdin: bool,
}
