use std::path::{Component, Path, PathBuf};

use actix_web::{web, HttpRequest, HttpResponse};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "frontend/dist/"]
struct EmbeddedAssets;

fn guess_mime(path: &str) -> &'static str {
    mime_guess::from_path(path)
        .first_raw()
        .unwrap_or("application/octet-stream")
}

#[derive(Clone)]
enum StaticSource {
    Embedded,
    Filesystem { dir: PathBuf },
}

#[derive(Clone)]
pub struct StaticAssets {
    source: StaticSource,
}

impl StaticAssets {
    pub fn from_env() -> Self {
        let mode = std::env::var("STATIC_MODE").unwrap_or_else(|_| "embedded".to_string());
        if mode == "fs" {
            let dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "frontend/dist".to_string());
            return Self {
                source: StaticSource::Filesystem {
                    dir: PathBuf::from(dir),
                },
            };
        }

        Self {
            source: StaticSource::Embedded,
        }
    }

    pub fn embedded() -> Self {
        Self {
            source: StaticSource::Embedded,
        }
    }

    pub fn source_description(&self) -> String {
        match &self.source {
            StaticSource::Embedded => "embedded UI assets".to_string(),
            StaticSource::Filesystem { dir } => {
                format!("filesystem UI assets from {}", dir.display())
            }
        }
    }

    async fn get(&self, rel_path: &str) -> Option<Vec<u8>> {
        match &self.source {
            StaticSource::Embedded => EmbeddedAssets::get(rel_path).map(|a| a.data.into_owned()),
            StaticSource::Filesystem { dir } => {
                let full_path = safe_join(dir, rel_path)?;
                tokio::fs::read(full_path).await.ok()
            }
        }
    }
}

fn safe_join(base: &Path, rel: &str) -> Option<PathBuf> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return None;
    }

    if rel_path.components().any(|c| {
        matches!(
            c,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return None;
    }

    Some(base.join(rel_path))
}

pub async fn static_route(req: HttpRequest, assets: web::Data<StaticAssets>) -> HttpResponse {
    let requested = req.match_info().query("tail");
    let path = if requested.is_empty() {
        "index.html"
    } else {
        requested
    };

    let try_paths = if path.contains('.') {
        vec![path.to_string()]
    } else {
        vec!["index.html".to_string()]
    };

    for p in try_paths {
        if let Some(body) = assets.get(&p).await {
            return HttpResponse::Ok().content_type(guess_mime(&p)).body(body);
        }
    }

    HttpResponse::NotFound().finish()
}
