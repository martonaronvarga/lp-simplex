use lp_simplex::rational::Rational;
use lp_simplex::simplex::{LinearProgram, SimplexSolver, parse_lp};
use lp_simplex::solution::Solution;
use num_traits::{Signed, Zero};

fn dot(a: &[Rational], b: &[Rational]) -> Rational {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn solve(text: &str) -> (LinearProgram, Solution) {
    let lp = parse_lp(text).unwrap();
    let solution = SimplexSolver::new(lp.clone()).solve().unwrap();
    (lp, solution)
}

#[track_caller]
fn optimal(text: &str, expected: &str) {
    let (lp, solution) = solve(text);
    let Solution::Optimal {
        objective,
        primal,
        dual,
    } = solution
    else {
        panic!("expected optimum for {text:?}, got {solution:?}");
    };

    assert_eq!(objective, expected.parse().unwrap(), "{text:?}");
    assert_eq!(primal.len(), lp.n);
    assert_eq!(dual.len(), lp.m);
    assert!(primal.iter().all(|x| !x.is_negative()));
    for i in 0..lp.m {
        let row = dot(lp.a.row(i), &primal);
        assert_eq!(row, lp.b[i], "Ax != b at row {i}");
    }
    for (j, x) in primal.iter().enumerate() {
        let lhs: Rational = dual
            .iter()
            .enumerate()
            .map(|(i, y)| lp.a.index(i, j) * y)
            .sum();
        assert!(lhs >= lp.c[j], "dual infeasible at column {j}");
        if !x.is_zero() {
            assert_eq!(lhs, lp.c[j], "complementary slackness at column {j}");
        }
    }
    assert_eq!(dot(&lp.c, &primal), objective);
    assert_eq!(dot(&lp.b, &dual), objective);
}

#[track_caller]
fn unbounded(text: &str) {
    let (lp, solution) = solve(text);
    let Solution::Unbounded { direction } = solution else {
        panic!("expected unbounded LP for {text:?}, got {solution:?}");
    };
    assert_eq!(direction.len(), lp.n);
    assert!(direction.iter().all(|d| !d.is_negative()));
    for i in 0..lp.m {
        let row = dot(lp.a.row(i), &direction);
        assert!(row.is_zero(), "Ad != 0 at row {i}");
    }
    assert!(dot(&lp.c, &direction).is_positive());
}

#[test]
fn scaled_basis() {
    optimal(include_str!("../examples/42.lp"), "42");
    optimal("2\n1\n1 2\n2 3 10", "20/3");
}

#[test]
fn negative_rhs() {
    optimal("1\n1\n3\n-2 -8", "12");
    optimal("3\n2\n1 2 4\n-1 -1 -1 -6\n1 2 0 4", "20");
}

#[test]
fn zero_basic_artificial_can_leave_on_a_non_unit_column() {
    optimal("1\n1\n1\n-2 0", "0");
    optimal("2\n2\n1 1\n1 1 4\n0 -3 0", "4");
}

#[test]
fn redundant_rows_preserve_original_dual_dimension() {
    optimal("2\n2\n1 1\n1 1 5\n2 2 10", "5");
    optimal("4\n3\n1 1 1 1\n1 1 1 1 20\n1 1 0 0 10\n0 0 1 1 10", "20");
    optimal("2\n3\n1 2\n0 0 0\n-1 -1 -5\n2 2 10", "10");
    optimal("1\n1\n-1\n0 0", "0");
}

#[test]
fn unbounded_directions() {
    unbounded("1\n0\n1");
    unbounded("1\n1\n1\n0 0");
    unbounded("2\n1\n1 1\n1 -1 0");
    unbounded("2\n1\n1 2\n1 -1 5");
}

#[test]
fn infeasible() {
    for text in [
        "1\n1\n1\n0 1",
        "1\n2\n1\n1 1\n-1 -3",
        "2\n2\n1 1\n1 1 5\n-1 -1 -10",
        "2\n1\n1 1\n1 1 -1",
        "3\n4\n10 6 -10\n1 1 0 5\n0 0 1 0\n1 0 1 2\n0 1 1 1",
    ] {
        assert!(matches!(solve(text).1, Solution::Infeasible), "{text:?}");
    }
}

#[test]
fn identity_basis() {
    optimal("2\n2\n1 1\n1 0 4\n0 1 3", "7");
    optimal("2\n2\n1 2\n1 0 5\n0 1 8", "21");
    optimal("1\n1\n5\n1 7", "35");
}

#[test]
fn objective_signs_and_ties() {
    optimal("2\n1\n0 0\n1 1 10", "0");
    optimal("2\n1\n-1 -1\n1 1 15", "-15");
    optimal("2\n1\n2 4\n1 2 10", "20");
    optimal("2\n1\n1 1\n1 1 10", "10");
    optimal("2\n1\n2 3\n1 1 10", "30");
}

#[test]
fn exact_arithmetic() {
    optimal("2\n1\n1000 2000\n1 1 100", "200000");
    optimal("2\n1\n1/3 1/5\n1/2 1/4 5/7", "4/7");
    optimal(
        "1\n1\n1000000000000000000000000000000\n3 1",
        "1000000000000000000000000000000/3",
    );
    optimal(include_str!("../examples/blowup.lp"), "1988/988027");
}

#[test]
fn triangular_examples() {
    optimal(include_str!("../examples/klee_minty.lp"), "0");
    optimal(include_str!("../examples/klee_minty_hard.lp"), "262144");
}

#[test]
fn bland_rule_handles_degeneracy() {
    optimal(include_str!("../examples/bland.lp"), "0");
    // Beale's cycling example, with explicit slack variables.
    optimal(
        "7\n3\n10 -57 -9 -24 0 0 0\n1/2 -11/2 -5/2 9 1 0 0 0\n1/2 -3/2 -1/2 1 0 1 0 0\n1 0 0 0 0 0 1 1",
        "1",
    );
}

#[test]
fn empty_dimensions() {
    optimal("2\n0\n-1 0", "0");
    optimal("0\n1\n\n0", "0");
    optimal("0\n0\n\n", "0");
    assert!(matches!(solve("0\n1\n\n1").1, Solution::Infeasible));
}

#[test]
fn can_reuse_a_feasible_basis_with_another_objective() {
    use lp_simplex::tableau::Tableau;

    let lp = parse_lp("2\n2\n1 2\n1 2 4\n-2 -4 -8").unwrap();
    let mut tableau = Tableau::from_lp(&lp);
    tableau.phase1().unwrap();
    assert_eq!(tableau.m, 1);
    assert_eq!(tableau.matrix.cols, lp.n + 1);
    assert!(tableau.variables.iter().all(|v| !v.is_artificial()));
    for (cost, expected) in [(["1", "4"], "8"), (["3", "1"], "12")] {
        let c = cost.map(|v| v.parse().unwrap());
        let Solution::Optimal {
            objective, dual, ..
        } = tableau.phase2(&c)
        else {
            panic!("expected an optimal solution");
        };
        assert_eq!(objective, expected.parse().unwrap());
        assert_eq!(objective, tableau.objective_value());
        assert_eq!(objective, dot(&lp.b, &dual));
    }
}

#[test]
fn unit_basis_with_a_flipped_row() {
    optimal("3\n2\n0 0 2\n0 -1 -3 -12\n1 0 2 6", "6");
}

#[test]
fn ratio_ties_prefer_the_smallest_basic_variable() {
    use lp_simplex::tableau::Tableau;

    let lp = parse_lp("3\n2\n0 0 1\n0 1 1 3\n1 0 2 6").unwrap();
    let mut tableau = Tableau::from_lp(&lp);
    tableau.phase1().unwrap();
    assert_eq!(tableau.basis, [Some(1), Some(0)]);
    assert_eq!(tableau.leaving_row(2), Some(1));
}

#[test]
fn infeasible_triangular_systems() {
    use std::fmt::Write;

    // The last two equations force the penultimate variable below zero.
    for n in [5, 7, 10] {
        let mut text = format!("{n}\n{n}\n{}\n", "0 ".repeat(n));
        for i in 0..n {
            text.push_str(&"0 ".repeat(i));
            for j in i..n {
                write!(text, "{} ", 1 << (j - i)).unwrap();
            }
            writeln!(text, "{}", 1 << i).unwrap();
        }
        assert!(matches!(solve(&text).1, Solution::Infeasible));
    }
}

#[test]
fn manually_pivoted_basis_returns_original_dual() {
    use lp_simplex::tableau::Tableau;

    let lp = parse_lp(include_str!("../examples/42.lp")).unwrap();
    let mut tableau = Tableau::from_lp(&lp);
    tableau.pivot(0, 0);
    tableau.pivot(1, 1);
    let Solution::Optimal { dual, .. } = tableau.phase2(&lp.c) else {
        panic!("expected an optimal solution");
    };
    assert_eq!(dual, ["3", "5/2"].map(|v| v.parse().unwrap()));
}
