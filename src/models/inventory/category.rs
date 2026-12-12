use laravel::model::{create, model};
use laravel::time::Timestamp;

use crate::support::search_text;

#[model(table = "inventory.categories")]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Category {
    /// The category with this name, compared as search compares text, or a new one (PHP log 018).
    pub async fn find_or_add(name: &str) -> laravel::Result<Self> {
        let key = search_text::normalize([Some(name)]);
        let categories = Category::query().order_by(Category::id).get().await?;

        match categories
            .into_iter()
            .find(|category| search_text::normalize([Some(category.name.as_str())]) == key)
        {
            Some(category) => Ok(category),
            None => create!(Category { name: name.to_owned() }).await,
        }
    }
}
