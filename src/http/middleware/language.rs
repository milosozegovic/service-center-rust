use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::enums::core::Language;
use crate::models::User;
use crate::support::lang;

/// The signed-in user's language for everything the server words: validation and error messages, and the locale the
/// shell passes to Angular (ideas/007).
#[middleware]
pub async fn set_language(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let language = match auth.user().await? {
        Some(user) => user.current_language(),
        None => Language::installation(),
    };
    lang::set_current(language);

    Ok(next.run(request).await)
}
