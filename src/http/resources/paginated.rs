use laravel::pagination::Paginator;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::__dev::ComposeSchema;
use utoipa::openapi::RefOr;
use utoipa::openapi::schema::{ObjectBuilder, Schema};
use utoipa::{PartialSchema, ToSchema};

use super::references;
use crate::support::lang::t;

/// Laravel's paginated resource collection (ideas/005), from the framework's paginator, which has the same values in
/// another shape.
#[derive(Serialize)]
pub struct Paginated<T> {
    pub data: Vec<T>,
    pub links: PageLinks,
    pub meta: PageMeta,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PageLinks {
    #[schema(required = true)]
    pub first: Option<String>,
    #[schema(required = true)]
    pub last: Option<String>,
    #[schema(required = true)]
    pub prev: Option<String>,
    #[schema(required = true)]
    pub next: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct PageMeta {
    pub current_page: u64,
    #[schema(required = true)]
    pub from: Option<u64>,
    pub last_page: u64,
    /// Generated paginator links.
    #[schema(value_type = Vec<PageLink>, inline)]
    pub links: Vec<Value>,
    /// Base path for paginator generated URLs.
    #[schema(required = true)]
    pub path: Option<String>,
    /// Number of items shown per page.
    pub per_page: u64,
    /// Number of the last item in the slice.
    #[schema(required = true)]
    pub to: Option<u64>,
    /// Total number of items being paginated.
    pub total: u64,
}

/// What the description promises of each page link; the JSON also has the page's number, as Laravel's had.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct PageLink {
    #[schema(required = true)]
    url: Option<String>,
    label: String,
    active: bool,
}

/// The records by reference, and the links and details in place, as Scramble described them.
impl<T: ToSchema> ComposeSchema for Paginated<T> {
    fn compose(_generics: Vec<RefOr<Schema>>) -> RefOr<Schema> {
        ObjectBuilder::new()
            .property("data", references::<T>())
            .property("links", PageLinks::schema())
            .property("meta", PageMeta::schema())
            .required("data")
            .required("links")
            .required("meta")
            .into()
    }
}

impl<T: ToSchema> ToSchema for Paginated<T> {
    fn schemas(schemas: &mut Vec<(String, RefOr<Schema>)>) {
        schemas.push((T::name().into_owned(), T::schema()));
        T::schemas(schemas);
    }
}

impl<T> Paginated<T> {
    pub fn new<M: Serialize>(page: Paginator<M>, resource: impl FnMut(M) -> T) -> laravel::Result<Self> {
        let Value::Object(mut paginator) = serde_json::to_value(&page)? else {
            unreachable!("a paginator serializes as an object");
        };
        let mut url = |name: &str| paginator.remove(name).and_then(|url| url.as_str().map(str::to_owned));
        let links = PageLinks {
            first: url("first_page_url"),
            last: url("last_page_url"),
            prev: url("prev_page_url"),
            next: url("next_page_url"),
        };
        paginator.remove("data");

        let mut meta: PageMeta = serde_json::from_value(Value::Object(paginator))?;
        // the framework words "Previous" and "Next" in English
        let labels = [t("pagination.previous"), t("pagination.next")];
        let (first, last) = (0, meta.links.len().saturating_sub(1));
        for (index, label) in [first, last].into_iter().zip(labels) {
            if let Some(link) = meta.links.get_mut(index) {
                link["label"] = Value::String(label);
            }
        }

        Ok(Self {
            data: page.into_items().into_iter().map(resource).collect(),
            links,
            meta,
        })
    }
}
