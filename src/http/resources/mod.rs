use serde::Serialize;
use utoipa::__dev::ComposeSchema;
use utoipa::ToSchema;
use utoipa::openapi::schema::{ArrayBuilder, ObjectBuilder, Schema};
use utoipa::openapi::{Ref, RefOr};

pub mod crm;
mod paginated;
mod user;

pub use paginated::{PageLinks, PageMeta, Paginated};
pub use user::UserResource;

/// Laravel's resource wrapper: `{"data": …}`.
#[derive(Serialize)]
pub struct Data<T> {
    pub data: T,
}

impl<T> Data<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }
}

/// Refers to the record's schema, as Scramble did, where utoipa's derive would copy it in. utoipa describes a generic
/// body through `ComposeSchema`, which is why it's pinned exactly.
impl<T: ToSchema> ComposeSchema for Data<T> {
    fn compose(_generics: Vec<RefOr<Schema>>) -> RefOr<Schema> {
        ObjectBuilder::new()
            .property("data", Ref::from_schema_name(T::name()))
            .required("data")
            .into()
    }
}

impl<T: ToSchema> ToSchema for Data<T> {
    fn schemas(schemas: &mut Vec<(String, RefOr<Schema>)>) {
        schemas.push((T::name().into_owned(), T::schema()));
        T::schemas(schemas);
    }
}

/// A list of records by reference, for `Paginated`.
fn references<T: ToSchema>() -> ArrayBuilder {
    ArrayBuilder::new().items(Ref::from_schema_name(T::name()))
}
