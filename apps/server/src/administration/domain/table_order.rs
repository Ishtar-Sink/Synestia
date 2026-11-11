//! Ordem das tabelas pelas chaves estrangeiras, pais antes dos filhos, para importar sem violar FK.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TableOrderError {
    #[error("ciclo de chaves estrangeiras entre {0:?}")]
    Cycle(Vec<String>),
}

/// Ordenação topológica estável (Kahn), com desempate alfabético.
///
/// `foreign_keys` traz pares `(filha, pai)`; a chave de uma tabela para ela mesma é ignorada.
///
/// # Errors
///
/// `Cycle` com as tabelas que ficaram sem ordem.
pub fn order_tables(
    tables: &[String],
    foreign_keys: &[(String, String)],
) -> Result<Vec<String>, TableOrderError> {
    let mut parents: BTreeMap<&str, BTreeSet<&str>> = tables
        .iter()
        .map(|t| (t.as_str(), BTreeSet::new()))
        .collect();
    for (child, parent) in foreign_keys {
        if child != parent
            && parents.contains_key(parent.as_str())
            && let Some(set) = parents.get_mut(child.as_str())
        {
            set.insert(parent.as_str());
        }
    }
    let mut ordered = Vec::with_capacity(tables.len());
    while let Some(next) = parents
        .iter()
        .find(|(_, pending)| pending.is_empty())
        .map(|(table, _)| *table)
    {
        parents.remove(next);
        for pending in parents.values_mut() {
            pending.remove(next);
        }
        ordered.push(next.to_owned());
    }
    if parents.is_empty() {
        Ok(ordered)
    } else {
        Err(TableOrderError::Cycle(
            parents.keys().map(|t| (*t).to_owned()).collect(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    fn fk(child: &str, parent: &str) -> (String, String) {
        (child.to_owned(), parent.to_owned())
    }

    #[test]
    fn parents_come_before_children() {
        let tables = names(&["sessions", "recovery_codes", "accounts"]);
        let keys = [fk("sessions", "accounts"), fk("recovery_codes", "accounts")];

        assert_eq!(
            order_tables(&tables, &keys),
            Ok(names(&["accounts", "recovery_codes", "sessions"]))
        );
    }

    #[test]
    fn independent_tables_keep_alphabetical_order() {
        let tables = names(&["zeta", "alpha", "mid"]);

        assert_eq!(
            order_tables(&tables, &[fk("alpha", "alpha")]),
            Ok(names(&["alpha", "mid", "zeta"]))
        );
    }

    #[test]
    fn cycle_is_reported() {
        let tables = names(&["a", "b", "c"]);
        let keys = [fk("a", "b"), fk("b", "a")];

        assert_eq!(
            order_tables(&tables, &keys),
            Err(TableOrderError::Cycle(names(&["a", "b"])))
        );
    }
}
