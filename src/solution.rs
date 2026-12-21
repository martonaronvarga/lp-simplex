use std::fmt::{self, Display, Formatter};

use crate::rational::Rational;

#[derive(Debug, Clone)]
pub enum Solution {
    Optimal {
        objective: Rational,
        primal: Vec<Rational>,
        dual: Vec<Rational>,
    },
    Unbounded {
        direction: Vec<Rational>,
    },
    Infeasible,
}

fn write_vector(f: &mut Formatter<'_>, name: &str, values: &[Rational]) -> fmt::Result {
    write!(f, "{name}: [")?;
    for (i, value) in values.iter().enumerate() {
        if i > 0 {
            write!(f, ", ")?;
        }
        write!(f, "{value}")?;
    }
    writeln!(f, "]")
}

impl Display for Solution {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Optimal {
                objective,
                primal,
                dual,
            } => {
                writeln!(f, "Optimal solution")?;
                writeln!(f, "Objective: {objective}")?;
                write_vector(f, "Primal", primal)?;
                write_vector(f, "Dual", dual)
            }
            Self::Unbounded { direction } => {
                writeln!(f, "Unbounded")?;
                write_vector(f, "Direction", direction)
            }
            Self::Infeasible => writeln!(f, "Infeasible"),
        }
    }
}
