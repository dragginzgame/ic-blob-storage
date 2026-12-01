use super::*;
use ic_storage::{
    AllocationGrants, GenericAllocationPolicy, MemoryAuthority, MemoryRequest, MemoryRuntime,
    SealedDeclarationSnapshot, StableKey,
};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
fn catalog_reopens_v1_and_refuses_v3_without_writes() {
    let key = "catalog.control.v1";
    let backing = DefaultMemoryImpl::default();
    let mut runtime = MemoryRuntime::new(backing.clone()).unwrap();
    runtime
        .bootstrap(
            &SealedDeclarationSnapshot::new(vec![MemoryRequest::new("catalog", key).unwrap()])
                .unwrap(),
            &AllocationGrants::new(vec![MemoryAuthority::new("catalog", "catalog.").unwrap()])
                .unwrap(),
            &GenericAllocationPolicy,
        )
        .unwrap();
    let key = StableKey::parse(key).unwrap();
    let lease = || runtime.open_memory(&key).unwrap();
    let installation = Principal::from_slice(&[1, 1]);
    let blob = Principal::from_slice(&[2, 1]);
    let user = Principal::from_slice(&[3, 1]);
    let config = Installation {
        blob,
        users: vec![user],
    };
    drop(State::create(lease(), installation, config));
    let mut reopened = State::open(lease(), installation);
    assert_eq!(reopened.blob(), blob);
    assert!(reopened.catalog(user).unwrap().is_empty());
    let payload = reopened
        .cell
        .get()
        .strip_prefix(b"blob-catalog\x01")
        .unwrap();
    let previous = [&[3], payload].concat();
    reopened.cell.set(previous);
    drop(reopened);

    let before = backing.borrow().clone();
    let failure = catch_unwind(AssertUnwindSafe(|| State::open(lease(), installation)))
        .err()
        .unwrap();
    assert_eq!(
        failure.downcast_ref::<String>().map(String::as_str),
        Some("bounded application record: Version")
    );
    assert_eq!(*backing.borrow(), before);
}
