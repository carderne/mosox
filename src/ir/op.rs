//! These operators are slightly further generalised from
//! the structs in ir/mod.rs.

use anyhow::{Result, bail};

use crate::ir::{self, Expr, RelOp, VarType};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Bounds {
    Fixed(f64),
    Range(f64, f64),
}

/// Var bounds as declared, with expressions not yet evaluated
#[derive(Clone, Debug)]
pub enum DeclBounds {
    Fixed(Expr),
    Range(Option<Expr>, Option<Expr>),
}

impl DeclBounds {
    pub fn from_gmpl_bounds(var: &ir::Var) -> Result<Self> {
        if var.var_type == VarType::Binary {
            return Ok(Self::Range(
                Some(Expr::Number(0.0)),
                Some(Expr::Number(1.0)),
            ));
        }
        let mut lower = None;
        let mut upper = None;
        let mut fixed = None;
        for bound in &var.bounds {
            let value = Some(bound.value.clone());
            match bound.op {
                RelOp::Lt => bail!("less than not supported in var bounds"),
                RelOp::Le => upper = value,
                RelOp::Eq | RelOp::EqEq => fixed = value,
                RelOp::Ne | RelOp::Ne2 => bail!("not equal not supported in var bounds"),
                RelOp::Ge => lower = value,
                RelOp::Gt => bail!("greater than not supported in var bounds"),
            }
        }
        match fixed {
            Some(_) if lower.is_some() || upper.is_some() => {
                bail!("cannot specify fixed and inequality var bounds")
            }
            Some(fixed) => Ok(Self::Fixed(fixed)),
            None => Ok(Self::Range(lower, upper)),
        }
    }

    /// Evaluate the bound expressions with `eval`
    pub fn eval(&self, mut eval: impl FnMut(&Expr) -> Result<f64>) -> Result<Bounds> {
        Ok(match self {
            Self::Fixed(expr) => Bounds::Fixed(eval(expr)?),
            Self::Range(lower, upper) => Bounds::Range(
                lower.as_ref().map_or(Ok(f64::NEG_INFINITY), &mut eval)?,
                upper.as_ref().map_or(Ok(f64::INFINITY), &mut eval)?,
            ),
        })
    }

    /// The bounds if they are all numeric literals (the usual case, eg `>= 0`)
    pub fn as_const(&self) -> Option<Bounds> {
        fn literal(expr: &Expr) -> Result<f64> {
            match expr {
                Expr::Number(n) => Ok(*n),
                Expr::UnaryNeg(inner) => literal(inner).map(|n| -n),
                _ => bail!("not a literal"),
            }
        }
        self.eval(literal).ok()
    }
}

impl Bounds {
    pub fn to_range(self) -> std::ops::RangeInclusive<f64> {
        match self {
            Self::Range(lower, upper) => lower..=upper,
            Self::Fixed(v) => v..=v,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum RowType {
    LessThanOrEqual,
    Equal,
    GreaterThanOrEqual,
    /// Used for the objective function
    Unconstrained,
}

impl RowType {
    pub fn from_rel_op(op: &RelOp) -> Result<Self> {
        match op {
            RelOp::Lt => bail!("less than not supported in constraints"),
            RelOp::Le => Ok(RowType::LessThanOrEqual),
            RelOp::Eq | RelOp::EqEq => Ok(RowType::Equal),
            RelOp::Ne | RelOp::Ne2 => bail!("not equal not supported in constraints"),
            RelOp::Ge => Ok(RowType::GreaterThanOrEqual),
            RelOp::Gt => bail!("greater than not supported in constraints"),
        }
    }

    pub fn to_range(self, rhs: f64) -> std::ops::RangeInclusive<f64> {
        match self {
            Self::LessThanOrEqual => f64::NEG_INFINITY..=rhs,
            Self::GreaterThanOrEqual => rhs..=f64::INFINITY,
            Self::Equal => rhs..=rhs,
            Self::Unconstrained => f64::NEG_INFINITY..=f64::INFINITY,
        }
    }
}
