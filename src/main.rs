use std::{env, path::PathBuf};

use anyhow::{Context, Result, ensure};
use lp_simplex::io::read_input;
use lp_simplex::simplex::{SimplexSolver, parse_lp};

const USAGE: &str = "Usage: lp-simplex [FILE]\nWith no file, solve the bundled examples/42.lp.";

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let path = args.next();
    ensure!(args.next().is_none(), USAGE);

    let input = match path {
        Some(arg) if arg == "-h" || arg == "--help" => {
            println!("{USAGE}");
            return Ok(());
        }
        Some(arg) => {
            let path = PathBuf::from(arg);
            read_input(&path).with_context(|| format!("failed to read {}", path.display()))?
        }
        None => include_str!("../examples/42.lp").to_owned(),
    };

    let lp = parse_lp(&input)?;
    print!("{}", SimplexSolver::new(lp).solve()?);
    Ok(())
}
