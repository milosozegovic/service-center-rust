use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::User;

/// Signs out a user who was deactivated while signed in (PHP log 017). The API answers 401, which sends the SPA to the
/// login page; the shell just renders as signed out.
#[middleware]
pub async fn ensure_user_is_active(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|user| !user.is_active()) {
        auth.logout().await?;

        if request.path().starts_with("/api/") {
            return Err(laravel::abort_with(401, "Unauthenticated."));
        }
    }

    Ok(next.run(request).await)
}
