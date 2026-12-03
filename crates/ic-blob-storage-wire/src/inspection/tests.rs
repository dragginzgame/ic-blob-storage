use super::{RequestSchema, ResponseSchema};
use crate::{Contract, Management, Query, Update};
use ic_wire::{
    Message,
    typescript::{Method, PayloadLimits, SchemaRegistry, Wire},
};

fn check<C: Contract>()
where
    RequestSchema<C>: Wire,
    ResponseSchema<C>: Wire,
{
    let mut registry = SchemaRegistry::new(Default::default()).unwrap();
    registry
        .register::<Message<RequestSchema<C>>>("Request")
        .unwrap();
    registry
        .register::<Message<ResponseSchema<C>>>("Reply")
        .unwrap();
    let graph = registry.finish().unwrap();
    let payload = |limits: ic_wire::Limits| PayloadLimits {
        // IC Wire's fixed header includes the method ID and direction.
        bytes: (limits.bytes - 11) as u64,
        nodes: limits.nodes as u64,
        depth: limits.depth as u64,
    };
    let source = graph
        .method_module(
            &[Method {
                export: "codec",
                id: C::ID,
                request: "Request",
                response: "Reply",
                request_limits: payload(C::REQUEST_LIMITS),
                response_limits: payload(C::RESPONSE_LIMITS),
            }],
            "./runtime.js",
            &Default::default(),
            |_| {},
        )
        .unwrap();
    assert!(source.contains("export const codec"));
}

#[test]
fn all_blob_methods_generate_client_codecs() {
    check::<Update>();
    check::<Query>();
    check::<Management>();
}
