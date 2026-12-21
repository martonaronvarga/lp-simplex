use lp_simplex::{
    simplex::{SimplexSolver, parse_lp},
    solution::Solution,
};
use std::{fmt::Write, hint::black_box, time::Instant};

fn triangular(n: usize) -> String {
    let mut text = format!("{n}\n{n}\n");
    for i in 0..n {
        write!(text, "{} ", 1u64 << i).unwrap();
    }
    text.push('\n');
    for i in 0..n {
        for j in 0..n {
            if j < i {
                write!(text, "1/{} ", 1u64 << (i - j)).unwrap();
            } else {
                write!(text, "{} ", usize::from(j == i)).unwrap();
            }
        }
        writeln!(text, "{}", 1u64 << i).unwrap();
    }
    text
}

fn dense(n: usize) -> String {
    // Start with n slack variables. The second phase replaces all of them.
    let mut text = format!("{}\n{n}\n{}{}\n", 2 * n, "0 ".repeat(n), "1 ".repeat(n));
    for i in 0..n {
        for j in 0..n {
            write!(text, "{} ", usize::from(i == j)).unwrap();
        }
        for j in 0..n {
            write!(text, "{} ", if i == j { 3 } else { 1 }).unwrap();
        }
        writeln!(text, "{}", n + 2).unwrap();
    }
    text
}

fn main() {
    for (name, text, expected, iterations) in [
        ("triangular 10", triangular(10), 1_u64 << 18, 80),
        ("triangular 32", triangular(32), 1_u64 << 62, 5),
        ("dense 12", dense(12), 12, 8),
    ] {
        let solver = SimplexSolver::new(parse_lp(&text).unwrap());
        let Solution::Optimal { objective, .. } = solver.solve().unwrap() else {
            panic!("expected an optimal solution for {name}");
        };
        assert_eq!(objective.to_integer(), expected.into());
        assert!(objective.is_integer());

        let mut samples = [std::time::Duration::ZERO; 7];
        for elapsed in &mut samples {
            let start = Instant::now();
            for _ in 0..iterations {
                black_box(solver.solve().unwrap());
            }
            *elapsed = start.elapsed() / iterations;
        }
        samples.sort_unstable();
        println!(
            "{name}: {:?} per solve (median of {} batches of {iterations})",
            samples[samples.len() / 2],
            samples.len()
        );
    }
}
