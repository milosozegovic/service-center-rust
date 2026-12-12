use laravel::db;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::hash::Password;
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::{DatabaseRules, Rule, Rules, ValidatesRequest, invalid};
use utoipa::ToSchema;

use crate::enums::core::Role;
use crate::http::openapi::{
    AuthenticationException, AuthorizationException, ModelNotFoundException, ValidationException,
};
use crate::http::resources::Data;
use crate::http::resources::core::UserAccountResource;
use crate::models::User;
use crate::models::core::Role as RoleModel;
use crate::policies::core::UserPolicy;
use crate::support::collation;
use crate::support::lang::t;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct UserRequest {
    #[schema(value_type = String, required = true)]
    name: Option<String>,
    /// Letters, digits, "-" and "_". A user needs a username, an email, or both.
    #[transform(lowercase)]
    username: Option<String>,
    #[transform(lowercase)]
    email: Option<String>,
    #[schema(value_type = Role, required = true)]
    role: Option<String>,
    /// Required for a new user. For an existing one, a new password replaces theirs and ends their other sessions;
    /// your own is changed from the user menu instead.
    #[schema(value_type = String, required = true)]
    password: Option<Password>,
    /// A deactivated user can't sign in. Ignored when adding a user.
    #[schema(value_type = bool, required = false)]
    active: Option<bool>,
}

impl ValidatesRequest for UserRequest {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.can(UserPolicy::manage, ()).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let edited = edited(request).await?;
        let label = |field| v::attribute_in("core.user", field);

        let mut username = Rule::unique(User::username);
        let mut email = Rule::unique(User::email);
        if let Some(user) = &edited {
            username = username.ignore(user.id);
            email = email.ignore(user.id);
        }

        let mut rules = rules
            .field("name", [v::required(), v::max_length(255)])
            .field(
                "username",
                (v::alpha_dash_ascii(), v::max_length(50), v::unique(username)),
            )
            .field("email", (v::email(), v::max_length(255), v::unique(email)))
            .field(
                "role",
                [
                    v::required(),
                    v::enum_value(v::values_of(Role::ALL).iter().map(String::as_str)),
                ],
            );
        if self.email.is_none() {
            rules = rules.field("username", [v::required_without(&label("email"))]);
        }
        if self.username.is_none() {
            rules = rules.field("email", [v::required_without(&label("username"))]);
        }
        rules = match edited {
            Some(_) => rules.field("password", [v::min_length(8)]),
            None => rules.field("password", [v::required(), v::min_length(8)]),
        };

        Ok(v::labels_in(
            rules,
            "core.user",
            &["name", "username", "email", "role", "password", "active"],
        ))
    }
}

#[utoipa::path(
    get,
    path = "/users",
    operation_id = "users.index",
    tag = "User",
    summary = "List the users, deactivated ones included",
    responses(
        (status = 200, description = "Array of `UserAccountResource`", body = inline(Data<Vec<UserAccountResource>>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
    ),
)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<Vec<UserAccountResource>>>> {
    user.authorize(UserPolicy::manage, ()).await?;

    let users = User::query()
        .with(User::roles)
        .order_by(db::raw!(AssertSqlSafe(format!(r#"name collate "{}""#, collation::current()))).asc())
        .get()
        .await?;

    Ok(Json(Data::new(
        users.into_iter().map(UserAccountResource::from).collect(),
    )))
}

#[utoipa::path(
    post,
    path = "/users",
    operation_id = "users.store",
    tag = "User",
    summary = "Add a user who signs in with the username or email and the password given here",
    request_body = UserRequest,
    responses(
        (status = 200, description = "`UserAccountResource`", body = inline(Data<UserAccountResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn store(Valid(input): Valid<UserRequest>) -> laravel::Result<Created<Data<UserAccountResource>>> {
    let role = role(&input)?;

    let mut user = db::transaction(async |_| {
        let user = create!(User {
            name: input.name.clone().expect("required"),
            username: input.username.clone(),
            email: input.email.clone(),
            password: input.password.as_ref().expect("required"),
        })
        .await?;
        user.roles().attach(&role_model(role).await?).await?;

        Ok(user)
    })
    .await?;
    user.load(User::roles).await?;

    Ok(Created(Data::new(user.into())))
}

#[utoipa::path(
    put,
    path = "/users/{user}",
    operation_id = "users.update",
    tag = "User",
    summary = "Update a user, give them a new password, or deactivate or reactivate them. At least one active owner stays",
    params(("user" = i64, Path, description = "The user ID")),
    request_body = UserRequest,
    responses(
        (status = 200, description = "`UserAccountResource`", body = inline(Data<UserAccountResource>)),
        (status = 401, response = AuthenticationException),
        (status = 403, response = AuthorizationException),
        (status = 404, response = ModelNotFoundException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Authenticated(me): Authenticated<User>,
    Bound(mut user): Bound<User>,
    Valid(input): Valid<UserRequest>,
) -> laravel::Result<Json<Data<UserAccountResource>>> {
    let role = role(&input)?;
    let active = input.active.unwrap_or(true);
    user.load(User::roles).await?;

    // the PHP version's checks after its rules, once they passed
    let myself = user.id == me.id;
    if myself && !active {
        invalid!(active => t("core.errors.deactivate_self"));
    }
    if myself && input.password.is_some() {
        invalid!(password => t("core.errors.own_password"));
    }
    let still_owner = active && role == Role::Owner;
    if user.is_active() && user.primary_role() == Some(Role::Owner) && !still_owner && !other_owners(user.id).await? {
        if active {
            invalid!(role => t("core.errors.last_owner"));
        }
        invalid!(active => t("core.errors.last_owner"));
    }

    db::transaction(async |_| {
        let deactivated_at = match input.active {
            Some(true) => None,
            Some(false) => user.deactivated_at.or(Some(laravel::now().timestamp())),
            None => user.deactivated_at,
        };
        update!(user {
            name: input.name.clone().expect("required"),
            username: input.username.clone(),
            email: input.email.clone(),
            deactivated_at: deactivated_at,
        })
        .await?;
        // the other sessions end on their next request: the session keeps a fingerprint of the password hash
        if let Some(password) = &input.password {
            update!(user { password: password }).await?;
        }
        user.roles().sync([role_model(role).await?.id]).await?;

        Ok(())
    })
    .await?;
    user.load(User::roles).await?;

    Ok(Json(Data::new(user.into())))
}

async fn edited(request: &Request) -> laravel::Result<Option<User>> {
    if request.current_route().and_then(|route| route.param("user")).is_none() {
        return Ok(None);
    }

    Ok(Some(request.model("user").await?))
}

fn role(input: &UserRequest) -> laravel::Result<Role> {
    Ok(serde_json::from_value(serde_json::Value::from(input.role.clone()))?)
}

async fn role_model(role: Role) -> laravel::Result<RoleModel> {
    Ok(RoleModel::first_where(RoleModel::name.eq(role))
        .await?
        .expect("the installation's roles"))
}

async fn other_owners(user_id: u64) -> laravel::Result<bool> {
    User::query()
        .filter(User::with_role(&[Role::Owner]) & User::deactivated_at.is_null() & User::id.ne(user_id))
        .exists()
        .await
}
