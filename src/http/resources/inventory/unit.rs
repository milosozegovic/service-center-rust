use serde::Serialize;
use utoipa::ToSchema;

use crate::http::resources::described;
use crate::models::inventory::{Category, Unit};

#[derive(Serialize, ToSchema)]
pub struct UnitResource {
    pub id: u64,
    pub name: String,
}

described!(UnitResource);

impl From<Unit> for UnitResource {
    fn from(unit: Unit) -> Self {
        Self {
            id: unit.id,
            name: unit.name,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct CategoryResource {
    pub id: u64,
    pub name: String,
}

described!(CategoryResource);

impl From<Category> for CategoryResource {
    fn from(category: Category) -> Self {
        Self {
            id: category.id,
            name: category.name,
        }
    }
}
