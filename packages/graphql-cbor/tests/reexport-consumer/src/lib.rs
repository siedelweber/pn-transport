//! Isolated consumer of the optional GraphQL family exports.

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use pn_graphql_cbor::engine::extensions::{Extension, ExtensionContext, ExtensionFactory, NextExecute};
    use pn_graphql_cbor::engine::{EmptySubscription, Object, Schema, SimpleObject};

    struct Query;

    #[Object(crate = "::pn_graphql_cbor::engine", name = "ControlQuery")]
    impl Query {
        async fn ready(&self) -> bool {
            true
        }
    }

    struct Mutation;

    #[derive(SimpleObject)]
    #[graphql(crate = "::pn_graphql_cbor::engine", name = "ControlStartResult")]
    struct StartResult {
        ready: bool,
    }

    #[Object(crate = "::pn_graphql_cbor::engine", name = "ControlMutation")]
    impl Mutation {
        async fn start(&self) -> StartResult {
            StartResult { ready: true }
        }
    }

    #[derive(Clone)]
    struct TraceExtension;

    impl ExtensionFactory for TraceExtension {
        fn create(&self) -> Arc<dyn Extension> {
            Arc::new(self.clone())
        }
    }

    #[::pn_graphql_cbor::engine::async_trait::async_trait]
    impl Extension for TraceExtension {
        async fn execute(
            &self,
            context: &ExtensionContext<'_>,
            operation_name: Option<&str>,
            next: NextExecute<'_>,
        ) -> pn_graphql_cbor::engine::Response {
            next.run(context, operation_name).await
        }
    }

    /// ´test:integration:isolated-exports-build-schema´
    #[test]
    fn isolated_exports_build_schema() {
        let parsed = pn_graphql_cbor::parser::parse_query("query One { ready }").unwrap();
        assert_eq!(parsed.operations.iter().count(), 1);
        let _value = pn_graphql_cbor::value::Value::Null;
        let schema = Schema::build(Query, Mutation, EmptySubscription)
            .extension(TraceExtension)
            .finish();
        assert!(schema.sdl().contains("ControlStartResult"));
    }
}
