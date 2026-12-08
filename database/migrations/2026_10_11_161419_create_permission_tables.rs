use laravel::db::AnyTransaction;

/// spatie/laravel-permission's tables, as its migration made them for the PHP version (ideas/006).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("core.permissions", |table| {
            table.id();
            table.string("name");
            table.string("guard_name");
            table.timestamps();

            table.unique(["name", "guard_name"]);
        })
        .await?;

    tx.schema()
        .create("core.roles", |table| {
            table.id();
            table.string("name");
            table.string("guard_name");
            table.timestamps();

            table.unique(["name", "guard_name"]);
        })
        .await?;

    tx.schema()
        .create("core.model_has_permissions", |table| {
            table.big_integer("permission_id");
            table.string("model_type");
            table.big_integer("model_id");

            table.index(["model_id", "model_type"]).name("model_has_permissions_model_id_model_type_index");
            table.foreign(["permission_id"]).references("core.permissions", ["id"]).cascade_on_delete();
            table.primary(["permission_id", "model_id", "model_type"]).name("model_has_permissions_pkey");
        })
        .await?;

    tx.schema()
        .create("core.model_has_roles", |table| {
            table.big_integer("role_id");
            table.string("model_type");
            table.big_integer("model_id");

            table.index(["model_id", "model_type"]).name("model_has_roles_model_id_model_type_index");
            table.foreign(["role_id"]).references("core.roles", ["id"]).cascade_on_delete();
            table.primary(["role_id", "model_id", "model_type"]).name("model_has_roles_pkey");
        })
        .await?;

    tx.schema()
        .create("core.role_has_permissions", |table| {
            table.big_integer("permission_id");
            table.big_integer("role_id");

            table.foreign(["permission_id"]).references("core.permissions", ["id"]).cascade_on_delete();
            table.foreign(["role_id"]).references("core.roles", ["id"]).cascade_on_delete();
            table.primary(["permission_id", "role_id"]).name("role_has_permissions_pkey");
        })
        .await
}
