//! A origem de cada número, lida de `docs/origem-dos-dados.md`. Só os testes usam: eles exigem uma origem para
//! cada número dos arquivos de dados.

use std::collections::BTreeMap;

const DOC: &str = include_str!("../../docs/origem-dos-dados.md");

/// As linhas `| `chave` | origem |` do documento: chave (como `shape.ports.intake_deg`) e origem.
pub fn documented() -> BTreeMap<String, String> {
    DOC.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            let [key, why] = cells.as_slice() else {
                return None;
            };
            let key = key.strip_prefix('`')?.strip_suffix('`')?;
            Some((key.to_string(), why.to_string()))
        })
        .collect()
}
