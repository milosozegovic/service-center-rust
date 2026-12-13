//! Maintenance mode (ideas/021): `down` leaves a marker that every request reads, so the running server answers 503
//! while `bin/deploy` updates it, and `up` removes it.

use std::path::PathBuf;

use crate::config::operations::Maintenance;

pub fn marker() -> PathBuf {
    let config = laravel::config();

    config.app.base_path.join(&config.section::<Maintenance>().file)
}

pub fn is_down() -> bool {
    marker().exists()
}

pub async fn down() -> laravel::Result<()> {
    let marker = marker();
    if let Some(folder) = marker.parent() {
        tokio::fs::create_dir_all(folder).await?;
    }
    tokio::fs::write(&marker, laravel::now().timestamp().to_string()).await?;

    Ok(())
}

pub async fn up() -> laravel::Result<()> {
    match tokio::fs::remove_file(marker()).await {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}
