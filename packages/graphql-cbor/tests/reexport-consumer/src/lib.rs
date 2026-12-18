//! Isolated consumer of the GraphQL parser re-export.

#[cfg(test)]
mod tests {
    /// ´test:integration:isolated-parser-export-parses-query´
    #[test]
    fn isolated_parser_export_parses_query() {
        let parsed = pn_graphql_cbor::parser::parse_query("query One { ready }").unwrap();
        assert_eq!(parsed.operations.iter().count(), 1);
    }
}
