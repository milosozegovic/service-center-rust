use serde::Serialize;
use utoipa::__dev::ComposeSchema;
use utoipa::ToSchema;
use utoipa::openapi::schema::{AllOfBuilder, ArrayBuilder, ObjectBuilder, Schema};
use utoipa::openapi::{Ref, RefOr};

pub mod core;
pub mod crm;
pub mod inventory;
mod paginated;
mod user;
pub mod work;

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

/// How a response refers to a record's schema, as Scramble did: by reference, or for a record with relations it
/// might leave out, such as a tool, as the reference joined with an empty object (ideas/015). The SPA's types read
/// them so.
pub trait Described {
    fn reference() -> RefOr<Schema>;

    fn schemas(schemas: &mut Vec<(String, RefOr<Schema>)>);
}

macro_rules! described {
    ($resource:ty) => {
        $crate::http::resources::described!($resource, |reference: ::utoipa::openapi::Ref| reference.into());
    };
    ($resource:ty, $reference:expr) => {
        impl $crate::http::resources::Described for $resource {
            fn reference() -> ::utoipa::openapi::RefOr<::utoipa::openapi::schema::Schema> {
                let reference = ::utoipa::openapi::Ref::from_schema_name(<$resource as ::utoipa::ToSchema>::name());
                ($reference)(reference)
            }

            fn schemas(
                schemas: &mut Vec<(
                    String,
                    ::utoipa::openapi::RefOr<::utoipa::openapi::schema::Schema>,
                )>,
            ) {
                schemas.push((
                    <$resource as ::utoipa::ToSchema>::name().into_owned(),
                    <$resource as ::utoipa::PartialSchema>::schema(),
                ));
                <$resource as ::utoipa::ToSchema>::schemas(schemas);
            }
        }
    };
}
pub(crate) use described;

described!(UserResource);

/// A reference joined with an empty object, as Scramble described a resource with `whenLoaded` relations.
pub fn with_relations(reference: Ref) -> RefOr<Schema> {
    AllOfBuilder::new().item(reference).item(ObjectBuilder::new()).into()
}

/// A record in a list that Scramble described as its reference joined with an empty object, where a single one is
/// the plain reference, as for work orders.
#[derive(Serialize)]
#[serde(transparent)]
pub struct WithRelations<T>(pub T);

impl<T: ToSchema> Described for WithRelations<T> {
    fn reference() -> RefOr<Schema> {
        with_relations(Ref::from_schema_name(T::name()))
    }

    fn schemas(schemas: &mut Vec<(String, RefOr<Schema>)>) {
        schemas.push((T::name().into_owned(), T::schema()));
        T::schemas(schemas);
    }
}

/// utoipa composes a generic body's arguments too.
impl<T: ToSchema> ComposeSchema for WithRelations<T> {
    fn compose(_generics: Vec<RefOr<Schema>>) -> RefOr<Schema> {
        <Self as Described>::reference()
    }
}

impl<T: Described> Described for Vec<T> {
    fn reference() -> RefOr<Schema> {
        ArrayBuilder::new().items(T::reference()).into()
    }

    fn schemas(schemas: &mut Vec<(String, RefOr<Schema>)>) {
        T::schemas(schemas);
    }
}

/// utoipa describes a generic body through `ComposeSchema`, which is why it's pinned exactly.
impl<T: Described> ComposeSchema for Data<T> {
    fn compose(_generics: Vec<RefOr<Schema>>) -> RefOr<Schema> {
        ObjectBuilder::new()
            .property("data", T::reference())
            .required("data")
            .into()
    }
}

impl<T: Described> ToSchema for Data<T> {
    fn schemas(schemas: &mut Vec<(String, RefOr<Schema>)>) {
        T::schemas(schemas);
    }
}
