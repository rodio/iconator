use std::path::{Path, PathBuf};

use axum::{
    Router,
    body::Body,
    extract::Query,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use iconator::{get_icon_for_file, get_icon_for_folder};
use serde::Deserialize;
use tokio_util::io::ReaderStream;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/for_file", get(get_for_file)) // curl -i localhost:3000/for_file?path=build.rs
        .route("/for_folder", get(get_for_folder)); // curl -i localhost:3000/for_folder?path=src

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn get_for_file(query_param: Query<MyPath>) -> impl IntoResponse {
    let my_path = query_param.0;
    // I've implemented `AsRef<Path> for MyPath ` below so we don't have to use ugly
    // get_icon_for_file(<PathBuf as AsRef<Path>>::as_ref(&my_path.path));
    id_to_response(get_icon_for_file(my_path)).await
}

async fn get_for_folder(query_param: Query<MyPath>) -> impl IntoResponse {
    let my_path = query_param.0;
    id_to_response(get_icon_for_folder(my_path)).await
}

async fn id_to_response(id: Option<u64>) -> impl IntoResponse {
    let id = match id {
        Some(id) => id,
        None => return Err((StatusCode::NOT_FOUND, "Icon not found".to_string())),
    };

    let svg_file_path = format!("./icons/{}.svg", id);
    // We need to make sure that it is tokio's `File` indeed so that we do not block the runtime
    let file = match tokio::fs::File::open(svg_file_path).await {
        Ok(file) => file,
        // 500 because this should not happen if the map is correctly built
        Err(err) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("File not found: {}", err),
            ));
        }
    };
    // convert the `AsyncRead` into `Stream` and `Body`
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    let headers = [(header::CONTENT_TYPE, "image/svg+xml")];

    Ok((headers, body))
}

// allows us to automatically deserialize and fail with 400 bad request if the key is not `path`
// with a nice message `missing field `path``
#[derive(Deserialize, Debug)]
// #[serde(try_from = "PathBuf")]
struct MyPath {
    path: PathBuf,
}

// TODO: figure out how to enable `serde try_from` above
// it should be not TryFrom<PathBuf>, but TryFrom<SomethingElse>
// would have been easier with POST requests instead of query params
// but the idea is to leverage serde+axum to automatically validate user input
impl TryFrom<PathBuf> for MyPath {
    type Error = PathParseError;

    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        value.file_name().ok_or(PathParseError(
            "can not parse file name; terminates in `..`?".to_string(),
        ))?;
        value
            .extension()
            .ok_or(PathParseError("file has no extension".to_string()))?;
        Ok(MyPath { path: value })
    }
}

impl AsRef<Path> for MyPath {
    fn as_ref(&self) -> &Path {
        self.path.as_ref()
    }
}

pub struct PathParseError(String);

// could use thiserror or anyhow etc.
impl std::fmt::Display for PathParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "error: {}", self.0)
    }
}
