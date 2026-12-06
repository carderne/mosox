//! Expression evaluation: built-in functions and operators.

use mosox::{DatSource, GenOptions, Model, matrix_to_mps_string};

const OPTS: GenOptions = GenOptions {
    prune: false,
    check: true,
};

/// Compile a model and return its MPS output.
fn compile(model: &str) -> anyhow::Result<String> {
    let model = Model::parse(model)?;
    let compiled = model.compile(DatSource::default(), &OPTS)?;
    Ok(matrix_to_mps_string(&compiled, "test"))
}

/// RHS of the `c` row in a model with one var `x` and `s.t. c: x >= <expr>;`
fn eval(expr: &str) -> anyhow::Result<f64> {
    eval_with("", expr)
}

/// As `eval`, with `decls` (sets, params) declared first
fn eval_with(decls: &str, expr: &str) -> anyhow::Result<f64> {
    let mps = compile(&format!(
        "{decls}\nvar x; minimize obj: x; s.t. c: x >= {expr};\nend;"
    ))?;
    // A zero RHS is omitted from MPS
    match mps.lines().find(|l| l.trim_start().starts_with("RHS1 c ")) {
        Some(line) => Ok(line.split_whitespace().last().unwrap().parse()?),
        None => Ok(0.0),
    }
}

fn assert_eval(expr: &str, expected: f64) {
    let got = eval(expr).unwrap_or_else(|e| panic!("{expr}: {e:#}"));
    assert!(
        (got - expected).abs() < 1e-9,
        "{expr}: expected {expected}, got {got}"
    );
}

fn assert_eval_err(expr: &str, msg: &str) {
    let err = format!("{:#}", eval(expr).expect_err(expr));
    assert!(err.contains(msg), "{expr}: expected {msg:?} in {err:?}");
}

#[test]
fn power_operators() {
    assert_eval("2 ^ 3", 8.0);
    assert_eval("2 ** 3", 8.0);
    assert_eval("(1 + 0.5) ** 2", 2.25);
    // Right associative, binds tighter than * and unary minus
    assert_eval("2 ** 3 ** 2", 512.0);
    assert_eval("3 * 2 ** 2", 12.0);
    assert_eval("-2 ** 2", -4.0);
    assert_eval("2 * 3", 6.0);
}

#[test]
fn exp_and_log() {
    assert_eval("exp(0)", 1.0);
    assert_eval("exp(1)", std::f64::consts::E);
    assert_eval("log(exp(2))", 2.0);
    assert_eval("log10(1000)", 3.0);
    // Learning-curve style multiplier
    assert_eval("exp(log(0.8) * 2)", 0.64);
    assert_eval_err("log(0)", "log(0): non-positive argument");
    assert_eval_err("exp(1000)", "out of range");
}

#[test]
fn min_max_args() {
    assert_eval("min(1, 2)", 1.0);
    assert_eval("max(1, 2)", 2.0);
    assert_eval("min(3, -1, 2)", -1.0);
    assert_eval("max(4)", 4.0);
    assert_eval("min(1, max(0, 0.5 - 2))", 0.0);
    assert_eval("min(1, max(0, 1.5))", 1.0);
    assert_eval_err("min()", "min() given 0 argument(s)");
}

#[test]
fn other_builtins() {
    assert_eval("abs(-2.5)", 2.5);
    assert_eval("ceil(1.2)", 2.0);
    assert_eval("floor(-1.2)", -2.0);
    assert_eval("sqrt(16)", 4.0);
    assert_eval("round(2.5)", 3.0);
    assert_eval("round(1.23456, 2)", 1.23);
    assert_eval("trunc(-2.7)", -2.0);
    assert_eval("trunc(1.23456, 3)", 1.234);
    assert_eval("atan(1, 1) * 4", std::f64::consts::PI);
    assert_eval("cos(0) + sin(0)", 1.0);
    assert_eval_err("sqrt(-1)", "sqrt(-1): negative argument");
    assert_eval_err("abs(1, 2)", "abs() given 2 argument(s)");
    assert_eval_err("round(1, 0.5)", "non-integer second argument");
}

#[test]
fn gmtime() {
    // 2023-11-14, so any current clock is later
    assert!(eval("gmtime()").unwrap() > 1.7e9);
    // As a param, as in `param StartTime := gmtime();`
    let mps = compile(
        "param StartTime := gmtime();\nvar x; minimize obj: x;\n\
         s.t. c: x >= if StartTime > 0 then 1 else 2;\nend;",
    )
    .unwrap();
    assert!(mps.contains("RHS1 c 1"), "{mps}");
}

#[test]
fn builtin_names_still_usable_as_params() {
    // Only `name(` is a function call, so `log[i]` is a param
    let mps = compile(
        "set I := {1, 2};\nparam log{I} := 3;\nparam exp2 := 4;\nvar x;\n\
         minimize obj: x;\ns.t. c: x >= log[1] + exp2;\nend;",
    )
    .unwrap();
    assert!(mps.contains("RHS1 c 7"), "{mps}");
}

#[test]
fn arith_set_computed_bounds() {
    let decls = "param N := 4;\nparam MaxAge := 2.5;\n\
                 set AGES := 0 .. (floor(MaxAge) * 2);\n\
                 set ODD := 1 .. 2 * N by 2;\n\
                 set DOWN := N .. 0 by -2;";
    assert_eval_with(decls, "card(AGES)", 5.0);
    assert_eval_with(decls, "sum{a in AGES} a", 10.0);
    // `..` binds looser than arithmetic: 1..N-1 is 1..(N-1)
    assert_eval_with(decls, "card(1..N-1)", 3.0);
    assert_eval_with(decls, "sum{i in ODD} i", 16.0);
    assert_eval_with(decls, "sum{i in DOWN} i", 6.0);
    assert_eval_with(decls, "card(5..1)", 0.0);
    // Bounds can use dummy indices
    assert_eval_with(decls, "sum{i in 1..3, j in i..3} 1", 6.0);
    assert_eval_with(decls, "card(1. .. 3.)", 3.0);
}

#[test]
fn arith_set_errors() {
    let err = |expr: &str| format!("{:#}", eval_with("", expr).expect_err(expr));
    assert!(err("card(0..1.5)").contains("non-negative integer, got 1.5"));
    assert!(err("card(1..3 by 0)").contains("non-zero integer, got 0"));
}

fn assert_eval_with(decls: &str, expr: &str, expected: f64) {
    let got = eval_with(decls, expr).unwrap_or_else(|e| panic!("{expr}: {e:#}"));
    assert!(
        (got - expected).abs() < 1e-9,
        "{expr}: expected {expected}, got {got}"
    );
}

#[test]
fn setof_expression_integrand() {
    let decls = "set Y := {2020, 2030};\nset P{y in Y} := 1..2;\n\
                 param Order{y in Y, p in P[y]} := 10 * p + (y - 2020) / 10;\n\
                 set ORDERED := setof{y in Y, p in P[y]} (y, p, Order[y, p]);\n\
                 set SHIFTED := setof{y in Y} y + 1;\n\
                 set PLAIN := setof{y in Y, p in P[y]} p;";
    assert_eval_with(decls, "card(ORDERED)", 4.0);
    assert_eval_with(decls, "sum{(y, p, o) in ORDERED} o", 10. + 20. + 11. + 21.);
    assert_eval_with(decls, "sum{(y, p, o) in ORDERED: o = 21} y", 2030.0);
    assert_eval_with(decls, "sum{y in SHIFTED} y", 2021.0 + 2031.0);
    // Duplicates are removed
    assert_eval_with(decls, "card(PLAIN)", 2.0);
    // Tuple membership against a computed element
    assert_eval_with(decls, "if (2030, 1, Order[2030, 1]) in ORDERED then 1", 1.0);
    // Outer dummies are visible inside setof
    assert_eval_with(decls, "sum{y in Y} card(setof{p in P[y]} (y, p))", 4.0);
}

#[test]
fn setof_errors() {
    let err = format!(
        "{:#}",
        eval_with("", "card(setof{i in 1..2} i - 5)").unwrap_err()
    );
    assert!(err.contains("cannot be a set element"), "{err}");
}

/// The BOUNDS lines of the MPS output
fn bounds(model: &str) -> Vec<String> {
    let mps = compile(model).unwrap_or_else(|e| panic!("{e:#}"));
    let start = mps.find("BOUNDS\n").unwrap() + "BOUNDS\n".len();
    let end = mps.find("ENDATA").unwrap();
    mps[start..end]
        .lines()
        .map(|l| l.trim().to_string())
        .collect()
}

#[test]
fn var_bounds_from_expressions() {
    let model = "set R := {1, 2, 3};\n\
                 param Lower{r in R} := r;\n\
                 param Cap{r in R} := if r = 2 then 0 else 10 * r;\n\
                 param Fix := 4;\n\
                 var Units{r in R} >= Lower[r], <= (if Cap[r] = 0 then Infinity else Cap[r] ** 2);\n\
                 var Free{r in R} >= -Infinity, <= min(Lower[r], 2);\n\
                 var Fixed = Fix / 2;\n\
                 var Plain >= -5, <= 5;\n\
                 minimize obj: sum{r in R} (Units[r] + Free[r]) + Fixed + Plain;\nend;";
    assert_eq!(
        bounds(model),
        [
            "LO BND1 Units[1] 1",
            "UP BND1 Units[1] 100",
            "MI BND1 Free[1]",
            "UP BND1 Free[1] 1",
            "LO BND1 Units[2] 2",
            "MI BND1 Free[2]",
            "UP BND1 Free[2] 2",
            "LO BND1 Units[3] 3",
            "UP BND1 Units[3] 900",
            "MI BND1 Free[3]",
            "UP BND1 Free[3] 2",
            "FX BND1 Fixed 2",
            "LO BND1 Plain -5",
            "UP BND1 Plain 5",
        ]
    );
}

#[test]
fn var_bounds_integer_and_declared_infinity() {
    // A declared `Infinity` param takes precedence over the built-in
    let model = "param Infinity := 50;\nset R := {1, 2};\nparam Hi{r in R} := r * 3;\n\
                 var n{r in R} >= 1, <= Hi[r], integer;\n\
                 var m <= Infinity;\n\
                 minimize obj: sum{r in R} n[r] + m;\nend;";
    assert_eq!(
        bounds(model),
        [
            "LI BND1 n[1] 1",
            "UI BND1 n[1] 3",
            "LI BND1 n[2] 1",
            "UI BND1 n[2] 6",
            "MI BND1 m",
            "UP BND1 m 50",
        ]
    );
}

#[test]
fn var_bounds_errors() {
    let err = |model: &str| format!("{:#}", compile(model).map(|_| ()).expect_err(model));
    let msg = err("var x >= 0; var y >= x; minimize obj: x + y;\nend;");
    assert!(
        msg.contains("in bounds for y: var bound must be numeric"),
        "{msg}"
    );
    let msg = err("param p{i in 1..3};\nvar y{i in 1..3} >= p[i];\n\
                   minimize obj: sum{i in 1..3} y[i];\ndata;\nparam p := 1 1 2 2;\nend;");
    assert!(msg.contains("in bounds for y[3]"), "{msg}");
    let msg = err("var y = 1, >= 0; minimize obj: y;\nend;");
    assert!(
        msg.contains("cannot specify fixed and inequality var bounds"),
        "{msg}"
    );
}
