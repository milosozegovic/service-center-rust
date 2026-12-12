use laravel::routing::RouteModel;
use laravel::time::Timestamp;

/// A model that's archived by setting `deleted_at`, as Laravel's `SoftDeletes` did: no longer listed or found, while
/// what already points to it keeps it.
pub trait SoftDeletes {
    fn deleted_at(&self) -> Option<&Timestamp>;
}

/// A route-bound record that hasn't been archived: an archived one is a 404, as Laravel's binding left them out. Bind
/// it with `Bound<Active<Client>>`.
#[derive(Clone)]
pub struct Active<T>(pub T);

impl<T: RouteModel + SoftDeletes> RouteModel for Active<T> {
    const PARAMETER: &'static str = T::PARAMETER;
    type Key = T::Key;

    async fn find(key: Self::Key) -> laravel::Result<Option<Self>> {
        Ok(T::find(key)
            .await?
            .filter(|record| record.deleted_at().is_none())
            .map(Active))
    }
}
