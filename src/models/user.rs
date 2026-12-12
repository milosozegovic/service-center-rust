use std::sync::Arc;

use laravel::auth::{Authenticatable, RememberToken};
use laravel::db::{self, Condition};
use laravel::hash::PasswordHash;
use laravel::model::{Changes, Draft, Faker, Hooks, IntoCreate, MorphToMany, Relation, create, factory, model};
use laravel::time::Timestamp;

use crate::enums;
use crate::enums::core::{Language, Permission};
use crate::models::core::{ModelRole, Role};

/// Staff without an email address have a username instead, so either one is enough (PHP log 006). `morph` is what
/// spatie's `model_type` holds, the PHP class's name, so imported role assignments keep working.
#[model(morph = "App\\Models\\User", hooks)]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: Option<String>,
    pub username: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deactivated_at: Option<Timestamp>,
    /// Unset until the user chooses one in the header; until then the installation's language applies.
    pub language: Option<Language>,

    /// One role per user in the UI, although the table allows several (PHP log 017).
    #[morph_to_many(ModelRole::model)]
    pub roles: MorphToMany<Role>,
}

impl User {
    pub fn is_active(&self) -> bool {
        self.deactivated_at.is_none()
    }

    /// The user's choice while the installation still offers it, otherwise the installation's.
    pub fn current_language(&self) -> Language {
        self.language
            .filter(|language| Language::enabled().contains(language))
            .unwrap_or_else(Language::installation)
    }

    /// Who a work order can be assigned to: active owners, managers and technicians (PHP log 016).
    pub fn assignable() -> Condition {
        User::deactivated_at.is_null()
            & Self::with_role(&[
                enums::core::Role::Owner,
                enums::core::Role::Manager,
                enums::core::Role::Technician,
            ])
    }

    /// Users with one of the roles, as spatie's `role()` scope found them.
    pub fn with_role(roles: &[enums::core::Role]) -> Condition {
        let names: Vec<String> = roles
            .iter()
            .filter_map(|role| serde_json::to_value(role).ok()?.as_str().map(str::to_owned))
            .collect();
        let morph = "App\\Models\\User";

        db::raw!(
            "exists (select 1 from core.model_has_roles join core.roles on core.roles.id = core.model_has_roles.role_id \
             where core.model_has_roles.model_type = {morph} and core.model_has_roles.model_id = users.id \
             and core.roles.name in ({...names}))"
        )
        .into()
    }

    /// The one role the UI gives a user, although the table allows several (PHP log 017). Needs the roles loaded.
    pub fn primary_role(&self) -> Option<enums::core::Role> {
        self.roles.first().map(|role| role.name)
    }

    /// Through the user's role, looked up once per request (ideas/006).
    pub async fn has_permission(&self, permission: Permission) -> laravel::Result<bool> {
        Ok(permissions(self.id).await?.contains(&permission))
    }
}

#[laravel::once]
async fn permissions(user_id: u64) -> laravel::Result<Arc<Vec<Permission>>> {
    let mut user = User::find_or_fail(user_id).await?;
    user.load(User::roles.with(Role::permissions)).await?;

    let permissions = user
        .roles
        .iter()
        .flat_map(|role| role.permissions.iter().map(|permission| permission.name));

    Ok(Arc::new(permissions.collect()))
}

/// Stored lowercase, because Postgres compares strings case-sensitively and sign-in lowercases what's typed.
impl Hooks for User {
    async fn creating(user: &mut Draft<Self>) -> laravel::Result<()> {
        for column in [User::email, User::username] {
            if let Some(Some(value)) = user.get(column) {
                let lowercase = value.to_lowercase();
                user.set(column, Some(lowercase));
            }
        }

        Ok(())
    }

    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        self.email = self.email.as_deref().map(str::to_lowercase);
        self.username = self.username.as_deref().map(str::to_lowercase);

        Ok(())
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
