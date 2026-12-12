mod common;

use app::enums::core::{Permission, Role};
use app::models::User;
use app::models::crm::Asset;
use app::testing::assign_role;
use common::assert_described;
use laravel::model::create;
use laravel::testing::prelude::*;

/// Each role against each area's endpoints, as the PHP version's `PermissionsTest`: a role gets 403 exactly when
/// `Role::permissions()` doesn't give it the endpoint's permission. A permitted request may still be refused by
/// validation, since the bodies are empty. Each phase adds its rows (ideas/009).
const ENDPOINTS: [(&str, &str, Permission, &str); 5] = [
    ("GET", "/api/clients", Permission::ClientsView, "clients.index"),
    ("GET", "/api/clients/{client}", Permission::ClientsView, "clients.show"),
    ("POST", "/api/clients", Permission::ClientsCreate, "clients.store"),
    (
        "PUT",
        "/api/clients/{client}",
        Permission::ClientsUpdate,
        "clients.update",
    ),
    (
        "DELETE",
        "/api/clients/{client}",
        Permission::ClientsDelete,
        "clients.destroy",
    ),
];

#[laravel::test]
async fn enforces_each_roles_permissions(app: Application) -> laravel::Result<()> {
    for role in Role::ALL {
        for (method, uri, permission, operation) in ENDPOINTS {
            let asset = Asset::factory().from_template().await?.create().await?;
            let user = create!(User::factory() {}).await?;
            assign_role(&user, role).await?;

            let uri = uri
                .replace("{client}", &asset.client_id.to_string())
                .replace("{asset}", &asset.id.to_string());
            let request = match method {
                "GET" => app.get(&uri),
                "POST" => app.post(&uri),
                "PUT" => app.put(&uri),
                _ => app.delete(&uri),
            };
            let response = request.acting_as(&user).json(json!({})).await;

            let allowed = role.permissions().contains(&permission);
            assert_eq!(
                response.status().as_u16() == 403,
                !allowed,
                "{role:?} {method} {uri}: {}",
                response.status()
            );
            if response.status().is_success() {
                assert_described(&response, operation);
            }
        }
    }

    Ok(())
}
