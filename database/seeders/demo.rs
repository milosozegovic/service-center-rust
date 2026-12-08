use laravel::db::{self, seeder};
use laravel::model::create;

use crate::models::crm::{Asset, Client};

/// Sample data for local development, never part of an installation's seed: `make demo`. Each part only runs while its
/// table is empty, so running it again adds nothing.
///
/// The PHP version's demo also takes in 30 work orders and receives parts. Those go through the intake and stock
/// actions, so they come with the phases that port them (ideas/012).
#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    if !Client::query().exists().await? {
        Client::factory().count(45).create().await?;
        Client::factory().company().count(15).create().await?;
        create!([
            Client::factory() { name: "Ђорђе Петровић", city: "Бања Лука", phone: "065/123-456" },
            Client::factory() { name: "Đorđe Čolić", city: "Bijeljina" },
        ])
        .await?;
    }

    if !Asset::query().exists().await? {
        let clients = Client::query().order_by(db::random()).limit(40).get().await?;

        for client in &clients {
            Asset::factory()
                .from_template()
                .await?
                .count(rand::random_range(1..=3))
                .for_(Asset::client, client)
                .create()
                .await?;
        }
    }

    Ok(())
}
