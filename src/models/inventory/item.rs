use laravel::model::{BelongsTo, Changes, Draft, HasMany, Hooks, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use super::{Category, StockLevel, StockMovement, Unit};
use crate::models::SoftDeletes;
use crate::support::{money, search_text};

/// Something the business stocks: a spare part, a consumable, a tool for sale (PHP log 010).
#[model(table = "inventory.items", hooks)]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub unit_id: u64,
    pub category_id: Option<u64>,
    pub manufacturer: Option<String>,
    pub part_number: String,
    /// The part number without case, spaces, dots or dashes, for the duplicate warning (PHP log 018).
    #[serde(skip)]
    pub part_number_key: Option<String>,
    pub sku: Option<String>,
    pub barcode: Option<String>,
    pub compatible_models: Option<String>,
    /// Both amounts, and which one was typed (PHP log 006).
    pub price_net: Option<Decimal>,
    pub price_gross: Option<Decimal>,
    pub price_includes_vat: Option<bool>,
    pub notes: Option<String>,
    #[serde(skip)]
    pub search_text: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub unit: BelongsTo<Unit>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
    #[has_many]
    pub stock_levels: HasMany<StockLevel>,
    #[has_many]
    pub movements: HasMany<StockMovement>,
}

impl SoftDeletes for Item {
    fn deleted_at(&self) -> Option<&Timestamp> {
        self.deleted_at.as_ref()
    }
}

/// A price's net and gross amounts and which one was typed, all null without a price (PHP log 006).
pub struct Price {
    pub net: Option<Decimal>,
    pub gross: Option<Decimal>,
    pub includes_vat: Option<bool>,
}

impl Price {
    /// The typed amount, and the other one at the rate.
    pub fn typed(price: Option<Decimal>, includes_vat: bool, rate: &Decimal) -> Self {
        match price {
            Some(price) => {
                let (net, gross) = money::amounts(&price, includes_vat, rate);
                Self {
                    net: Some(net),
                    gross: Some(gross),
                    includes_vat: Some(includes_vat),
                }
            }
            None => Self {
                net: None,
                gross: None,
                includes_vat: None,
            },
        }
    }
}

/// The search text and part number key follow the columns they're made of.
impl Hooks for Item {
    async fn creating(item: &mut Draft<Self>) -> laravel::Result<()> {
        let text = |column| item.get(column).cloned().flatten();
        let searched = Searched {
            name: item.get(Item::name).cloned().unwrap_or_default(),
            manufacturer: text(Item::manufacturer),
            compatible_models: text(Item::compatible_models),
            category_id: item.get(Item::category_id).copied().flatten(),
            part_number: item.get(Item::part_number).cloned().unwrap_or_default(),
            sku: text(Item::sku),
            barcode: text(Item::barcode),
        };

        let (part_number_key, search_text) = searched.keys().await?;
        item.set(Item::part_number_key, part_number_key);
        item.set(Item::search_text, search_text);

        Ok(())
    }

    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        let searched = Searched {
            name: self.name.clone(),
            manufacturer: self.manufacturer.clone(),
            compatible_models: self.compatible_models.clone(),
            category_id: self.category_id,
            part_number: self.part_number.clone(),
            sku: self.sku.clone(),
            barcode: self.barcode.clone(),
        };

        (self.part_number_key, self.search_text) = searched.keys().await?;

        Ok(())
    }
}

struct Searched {
    name: String,
    manufacturer: Option<String>,
    compatible_models: Option<String>,
    category_id: Option<u64>,
    part_number: String,
    sku: Option<String>,
    barcode: Option<String>,
}

impl Searched {
    /// Codes are also stored without spaces, so "1 2 3 4567" is found as "1234567".
    async fn keys(self) -> laravel::Result<(Option<String>, String)> {
        let category = match self.category_id {
            Some(id) => {
                Category::query()
                    .filter(Category::id.eq(id))
                    .value(Category::name)
                    .await?
            }
            None => None,
        };
        let compact = |code: Option<&str>| search_text::compact(code);
        let [part_number, sku, barcode] = [
            Some(self.part_number.as_str()),
            self.sku.as_deref(),
            self.barcode.as_deref(),
        ]
        .map(compact);

        let search_text = search_text::normalize([
            Some(self.name.as_str()),
            self.manufacturer.as_deref(),
            self.compatible_models.as_deref(),
            category.as_deref(),
            Some(self.part_number.as_str()),
            self.sku.as_deref(),
            self.barcode.as_deref(),
            Some(part_number.as_str()),
            Some(sku.as_str()),
            Some(barcode.as_str()),
        ]);

        Ok(((!part_number.is_empty()).then_some(part_number), search_text))
    }
}
