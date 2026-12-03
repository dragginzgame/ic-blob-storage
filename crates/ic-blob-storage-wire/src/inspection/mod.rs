//! Wire schema projections of the shared Blob request and reply types.

use crate::projection::Project;
use ic_wire::typescript::{GenerationError, SchemaContext, Wire};
use std::marker::PhantomData;

/// Schema of the fixed Serde body of a Blob protocol type.
/// Use `ic_wire::Message<Schema<T>>` for a complete sparse frame root.
pub struct Schema<T>(PhantomData<T>);

impl<T: Project> Wire for Schema<T> {
    fn schema(context: &mut SchemaContext) -> Result<serde_json::Value, GenerationError> {
        T::Schema::schema(context)
    }
}

/// Fixed request schema for a typed Blob contract.
pub type RequestSchema<C> = Schema<<C as crate::Contract>::Request>;

/// Fixed response schema for a typed Blob contract.
pub type ResponseSchema<C> = Schema<<C as crate::Contract>::Response>;

#[cfg(test)]
mod tests;
