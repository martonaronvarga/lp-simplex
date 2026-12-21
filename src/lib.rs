//! Two-phase primal simplex for maximizing cᵀx subject to Ax = b and x ≥ 0.
//!
//! ```
//! use lp_simplex::simplex::{SimplexSolver, parse_lp};
//! use lp_simplex::solution::Solution;
//!
//! let lp = parse_lp("2\n1\n1 2\n2 3 10")?;
//! let solver = SimplexSolver::new(lp);
//! let Solution::Optimal { objective, .. } = solver.solve()? else {
//!     panic!("expected an optimum");
//! };
//! assert_eq!(objective.to_string(), "20/3");
//! # Ok::<(), anyhow::Error>(())
//! ```

pub mod io;
pub mod matrix;
pub mod phase1;
pub mod phase2;
pub mod rational;
pub mod simplex;
pub mod solution;
pub mod tableau;
pub mod variable;
