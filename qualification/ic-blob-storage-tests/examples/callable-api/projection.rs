//! Project application-owned DTOs and reuse Wire schemas for their field types.

use ic_blob_storage::local::Error;
use ic_blob_storage_wire::inspection::Schema;
use ic_platform_types::Principal;
use ic_wire::typescript::Wire;
use std::num::NonZeroU128;

pub(super) trait Project {
    type Schema: Wire;
}

macro_rules! project_fields {
    ($($native:ty => $schema:ty),+ $(,)?) => {
        $(impl Project for $native { type Schema = $schema; })+
    };
}

project_fields!(
    () => (),
    u64 => u64,
    String => String,
    Principal => Principal,
    NonZeroU128 => Schema<NonZeroU128>,
    Error => Schema<Error>,
);

impl<T: Project> Project for Vec<T> {
    type Schema = Vec<T::Schema>;
}

impl<T: Project, E: Project> Project for Result<T, E> {
    type Schema = Result<T::Schema, E::Schema>;
}

impl<T: Project, U: Project> Project for (T, U) {
    type Schema = (T::Schema, U::Schema);
}

impl<const N: usize> Project for [u8; N]
where
    [u8; N]: Wire,
{
    type Schema = Self;
}
