use std::collections::HashMap;

use laravel::db::{self, IntoCondition, col, values};

use crate::models::core::CustomField;
use crate::models::crm::{Asset, AssetType};

/// Rebuilds the search text of tools after a change that's part of it, such as a renamed type or a field that became
/// searchable, so search finds them by the new value right away. Archived tools too; their `updated_at` stays, since
/// the tools didn't change.
pub async fn reindex_assets(which: impl IntoCondition) -> laravel::Result<()> {
    let searchable = CustomField::searchable_keys().await?;
    let types: HashMap<u64, String> = AssetType::query()
        .get()
        .await?
        .into_iter()
        .map(|asset_type| (asset_type.id, asset_type.name))
        .collect();

    for asset in Asset::query().filter(which).get().await? {
        let text = Asset::compose_search_text(
            types.get(&asset.asset_type_id).map(String::as_str),
            [
                asset.brand.as_deref(),
                asset.model.as_deref(),
                asset.identifier.as_deref(),
            ],
            &asset.custom_fields,
            &searchable,
        );

        db::table("crm.assets")
            .filter(col("id").eq(asset.id))
            .update(values! { search_text: text })
            .await?;
    }

    Ok(())
}
