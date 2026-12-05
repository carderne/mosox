use std::collections::{HashMap, HashSet};

use anyhow::{Context, Result, bail};
use indexmap::IndexMap;
use lasso::Spur;

use crate::{
    data::{DataSource, set_dimen},
    ir::{
        self, DomainPart, Index, VarType,
        interner::intern_resolve,
        model::Model,
        op::{Bounds, DeclBounds},
    },
    matrix::{
        constraint::{get_index_map, recurse, resolve_terms_to_num},
        param::{Param, create_param},
        set::SetCont,
    },
};

pub struct VarCont {
    pub var_type: VarType,
    pub bounds: VarContBounds,
}

pub enum VarContBounds {
    /// The same for every index, eg `>= 0`
    Const(Bounds),
    /// Evaluated per index, eg `>= Lower[r]`, with the var's domain for the dummy indices
    Computed {
        domain: Vec<DomainPart>,
        decl: DeclBounds,
    },
}

impl VarCont {
    /// The bounds of the var at `index`
    pub fn bounds(&self, index: &Index, lookups: &Lookups) -> Result<Bounds> {
        match &self.bounds {
            VarContBounds::Const(bounds) => Ok(*bounds),
            VarContBounds::Computed { domain, decl } => {
                let idx_val_map = get_index_map(domain, index)?;
                decl.eval(|expr| {
                    resolve_terms_to_num(&recurse(expr, lookups, &idx_val_map)?)?
                        .context("var bound must be numeric")
                })
            }
        }
    }
}

pub struct Lookups {
    pub set_map: IndexMap<Spur, SetCont>,
    pub var_map: HashMap<Spur, VarCont>,
    pub par_map: HashMap<Spur, Param>,
}

impl Lookups {
    pub fn new(model: &Model, mut source: impl DataSource) -> Result<Self> {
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
        let set_map = (model.sets.iter())
            .map(|decl| {
                let name = intern_resolve(decl.name);
                let data = source
                    .take_set(decl, set_dimen(decl, &decls))
                    .with_context(|| format!("in data for set '{name}'"))?;
                let decl = decl.clone();
                Ok((
                    decl.name,
                    SetCont {
                        decl,
                        data: data.unwrap_or_default(),
                    },
                ))
            })
            .collect::<Result<_>>()?;
        let par_map = (model.params.iter())
            .map(|decl| {
                let name = intern_resolve(decl.name);
                let values = source
                    .take_param(decl)
                    .with_context(|| format!("in data for param '{name}'"))?;
                Ok((decl.name, create_param(decl.clone(), values)))
            })
            .collect::<Result<_>>()?;
        let var_map = (model.vars.iter())
            .map(|var| {
                let name = intern_resolve(var.name);
                let decl = DeclBounds::from_gmpl_bounds(var)
                    .with_context(|| format!("in bounds for var '{name}'"))?;
                let bounds = match decl.as_const() {
                    Some(bounds) => VarContBounds::Const(bounds),
                    None => VarContBounds::Computed {
                        domain: var.domain.as_ref().map_or(vec![], |d| d.parts.clone()),
                        decl,
                    },
                };
                let cont = VarCont {
                    var_type: var.var_type,
                    bounds,
                };
                Ok((var.name, cont))
            })
            .collect::<Result<_>>()?;

        Ok(Lookups {
            set_map,
            var_map,
            par_map,
        })
    }
}
