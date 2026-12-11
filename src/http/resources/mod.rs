use serde::Serialize;

mod user;

pub use user::UserResource;

/// Laravel's resource wrapper: `{"data": …}`.
#[derive(Serialize)]
pub struct Data<T> {
    pub data: T,
}

impl<T> Data<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }
}
