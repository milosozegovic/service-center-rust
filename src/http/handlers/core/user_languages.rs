use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};
use utoipa::ToSchema;

use crate::enums::core::Language;
use crate::http::openapi::{AuthenticationException, ValidationException};
use crate::http::resources::{Data, UserResource};
use crate::models::User;
use crate::support::validation as v;

#[laravel::input]
#[derive(ToSchema)]
pub struct UpdateLanguage {
    /// One of the languages this installation offers.
    #[schema(value_type = Language, required = true)]
    language: Option<String>,
}

impl ValidatesRequest for UpdateLanguage {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    /// One of the languages this installation offers.
    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let offered = Language::enabled();

        Ok(rules
            .field(
                "language",
                [
                    v::required(),
                    v::enum_value(Language::ALL.map(Language::code)),
                    v::one_of(offered.iter().map(|language| language.code())),
                ],
            )
            .label("language", v::attribute_in("core.user", "language")))
    }
}

#[utoipa::path(
    put,
    path = "/user/language",
    operation_id = "user.language",
    summary = "Saves the signed-in user's language. The SPA reloads afterwards, since Angular's locale is fixed at startup",
    request_body = inline(UpdateLanguage),
    responses(
        (status = 200, description = "`UserResource`", body = inline(Data<UserResource>)),
        (status = 401, response = AuthenticationException),
        (status = 422, response = ValidationException),
    ),
)]
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateLanguage>,
) -> laravel::Result<Json<Data<UserResource>>> {
    let language = input.language.as_deref().and_then(Language::from_code);
    update!(user { language: language }).await?;

    Ok(Json(Data::new(UserResource::load(user).await?)))
}
