use laravel::db::{self, seeder};
use laravel::model::create;
use laravel::str;

use crate::config::default_user::DefaultUser;
use crate::enums::core::Role;
use crate::models::User;
use crate::models::core::Role as RoleModel;

/// The installation's first account, as its Owner, unless it already exists (PHP log 011).
#[seeder]
pub async fn default_user() -> laravel::Result<()> {
    super::roles().await?;

    let config = laravel::config().section::<DefaultUser>().clone();
    let lowercase = |value: Option<String>| {
        value
            .filter(|value| !value.is_empty())
            .map(|value| value.to_lowercase())
    };
    let (username, email) = (lowercase(config.username), lowercase(config.email));

    let mut lookups = Vec::new();
    if let Some(username) = &username {
        lookups.push(User::username.eq(username));
    }
    if let Some(email) = &email {
        lookups.push(User::email.eq(email));
    }
    if lookups.is_empty() {
        eprintln!("Set DEFAULT_USER_USERNAME or DEFAULT_USER_EMAIL.");
        return Ok(());
    }
    if User::query().filter(db::any(lookups)).exists().await? {
        println!("The default user already exists; left unchanged.");
        return Ok(());
    }

    let given = config.password.filter(|password| !password.is_empty());
    let generated = given.is_none();
    let password = given.unwrap_or_else(|| str::random(16));

    let user = create!(User {
        name: config.name,
        username: username.clone(),
        email: email.clone(),
        password: password.as_str(),
    })
    .await?;
    let owner = RoleModel::first_where(RoleModel::name.eq(Role::Owner))
        .await?
        .expect("the roles seeder made it");
    user.roles().attach(&owner).await?;

    println!("Created the default user [{}].", username.or(email).unwrap_or_default());
    if generated {
        println!("Generated password: {password}");
        println!("It is shown only once. Sign in and change it.");
    }

    Ok(())
}
