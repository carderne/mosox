//! Write resolved set and param data back out as GMPL `.dat` text

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use anyhow::{Context, Result, bail};
use lasso::Spur;

use crate::data::{DataSource, Layered, set_dimen};
use crate::ir::interner::intern_resolve;
use crate::ir::model::Model;
use crate::ir::{self, Index, ParamVal, SetVal, SetValTerminal};

/// The data `source` gives the model (over the model file's own `data;` section), as `.dat` text.
///
/// Sets and params are written in declaration order, in otoole's layout (tabbing form, with the
/// default in the header), leaving out param values equal to their default. Param values are
/// sorted by index; set members keep their order.
pub fn to_dat(model: &Model, source: impl DataSource) -> Result<String> {
    let mut source = Layered(source, model.data.clone());
    let declared: HashSet<Spur> = (model.sets.iter().map(|s| s.name))
        .chain(model.params.iter().map(|p| p.name))
        .collect();
    if let Some(name) = source.names().into_iter().find(|n| !declared.contains(n)) {
        bail!(
            "Data for '{}' has no matching model declaration",
            intern_resolve(name)
        );
    }

    let decls: HashMap<Spur, &ir::Set> = model.sets.iter().map(|s| (s.name, s)).collect();
    let mut out = String::from("# Data file written by mosox\n");
    for decl in &model.sets {
        let name = intern_resolve(decl.name);
        let values = source
            .take_set(decl, set_dimen(decl, &decls))
            .with_context(|| format!("in data for set '{name}'"))?;
        let Some(values) = values else { continue };
        let mut values: Vec<_> = values.into_iter().collect();
        values.sort_by(|a, b| cmp_index(&a.0, &b.0));
        for (index, members) in values {
            write!(out, "set {name}")?;
            if !index.is_empty() {
                write!(out, "[{}]", join(&index, ",", name)?)?;
            }
            out.push_str(" :=\n");
            for member in members.iter() {
                writeln!(out, "{}", member_text(member, name)?)?;
            }
            out.push_str(";\n");
        }
    }
    for decl in &model.params {
        let name = intern_resolve(decl.name);
        let values = source
            .take_param(decl)
            .with_context(|| format!("in data for param '{name}'"))?;
        let Some(values) = values else { continue };
        let default = values.default;
        if decl.domain.is_none() {
            // A scalar: its value, if any, else nothing (a default alone means nothing here)
            if let Some(value) = values.values.values().next() {
                writeln!(out, "param {name} := {};", val_text(value, name)?)?;
            }
            continue;
        }
        match default {
            Some(default) => writeln!(
                out,
                "param default {} : {name} :=",
                val_text(&default, name)?
            )?,
            None => writeln!(out, "param : {name} :=")?,
        }
        let mut rows: Vec<_> = (values.values.into_iter())
            .filter(|(_, v)| Some(*v) != default)
            .collect();
        rows.sort_by(|a, b| cmp_index(&a.0, &b.0));
        for (index, value) in rows {
            writeln!(
                out,
                "{} {}",
                join(&index, " ", name)?,
                val_text(&value, name)?
            )?;
        }
        out.push_str(";\n");
    }
    out.push_str("end;\n");
    Ok(out)
}

fn join(index: &Index, sep: &str, name: &str) -> Result<String> {
    let parts: Vec<String> = index
        .iter()
        .map(|v| member_text(v, name))
        .collect::<Result<_>>()?;
    Ok(parts.join(sep))
}

fn member_text(value: &SetVal, name: &str) -> Result<String> {
    Ok(match value {
        SetVal::Str(s) => symbol(intern_resolve(*s), name)?,
        SetVal::Int(n) => n.to_string(),
        SetVal::Tuple(vals) => {
            let parts: Vec<String> = (vals.iter())
                .map(|v| match v {
                    SetValTerminal::Str(s) => symbol(intern_resolve(*s), name),
                    SetValTerminal::Int(n) => Ok(n.to_string()),
                })
                .collect::<Result<_>>()?;
            format!("({})", parts.join(","))
        }
    })
}

fn val_text(value: &ParamVal, name: &str) -> Result<String> {
    Ok(match value {
        ParamVal::Str(s) => symbol(intern_resolve(*s), name)?,
        ParamVal::Num(n) => number(*n),
    })
}

/// A symbol as it can be read back from a `.dat` file: mosox's grammar has no quoted strings
/// in data, and `-` isn't allowed in param rows
fn symbol(s: &str, name: &str) -> Result<String> {
    let mut chars = s.chars();
    let ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !ok {
        bail!("'{s}' in data for '{name}' can't be written to a .dat file");
    }
    Ok(s.to_string())
}

/// The shortest text that reads back as the same number
fn number(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        // Without `.0`, and with -0 as 0
        format!("{}", n as i64)
    } else {
        format!("{n:?}")
    }
}

fn cmp_index(a: &Index, b: &Index) -> Ordering {
    a.iter().map(key).cmp(b.iter().map(key))
}

/// Ints before strings, each in their natural order
fn key(value: &SetVal) -> (u8, u32, String) {
    match value {
        SetVal::Int(n) => (0, *n, String::new()),
        SetVal::Str(s) => (1, 0, intern_resolve(*s).to_string()),
        SetVal::Tuple(_) => (2, 0, value.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use crate::{DatSource, GenOptions, Model, matrix_to_mps_string};

    const MODEL: &str = "
        set S;
        set T dimen 2;
        set U{S};
        param p{S} default 1;
        param q{S, S} default 0;
        param r;
        param name{S} symbolic;
        var x{S} >= 0;
        minimize obj: sum{s in S} p[s] * x[s] + r;
        s.t. c{s in S}: x[s] >= sum{t in S} q[s, t];
    ";

    const DAT: &str = "
        set S := b a c_1 2015;
        set T := (a,1) (b,2);
        set U[a] := x y;
        set U[b] := ;
        param default 1 : p := a 2 b 1 c_1 0.1;
        param q := [a,*] b 1e-7 a 3 [b,b] -2.5;
        param r := 4;
        param name := a foo b bar;
    ";

    #[test]
    fn round_trip() {
        let model = Model::parse(MODEL).unwrap();
        let dat = super::to_dat(&model, DatSource::parse(DAT).unwrap()).unwrap();
        assert_eq!(
            dat,
            "# Data file written by mosox
set S :=
b
a
c_1
2015
;
set T :=
(a,1)
(b,2)
;
set U[a] :=
x
y
;
set U[b] :=
;
param default 1 : p :=
a 2
c_1 0.1
;
param : q :=
a a 3
a b 1e-7
b b -2.5
;
param r := 4;
param : name :=
a foo
b bar
;
end;
"
        );
        // Reads back to the same matrix
        let opts = GenOptions {
            prune: true,
            check: true,
        };
        let mps = |source| matrix_to_mps_string(&model.compile(source, &opts).unwrap(), "m");
        assert_eq!(
            mps(DatSource::parse(&dat).unwrap()),
            mps(DatSource::parse(DAT).unwrap())
        );
    }

    #[test]
    fn rejects_unwritable_symbols() {
        let model = Model::parse("set S; param p{S} symbolic; var x; minimize o: x;").unwrap();
        let mut source = crate::TableSource::new();
        let batch = arrow_array::RecordBatch::try_from_iter([(
            "S",
            std::sync::Arc::new(arrow_array::StringArray::from(vec!["has space"])) as _,
        )])
        .unwrap();
        source.add("S", batch);
        let err = super::to_dat(&model, source).unwrap_err();
        assert!(err.to_string().contains("can't be written"), "{err}");
    }
}
