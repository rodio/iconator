use std::path::{Path, PathBuf};

use axum::{Router, extract::Query, response::IntoResponse, routing::get};
use iconator::get_icon_for_file;
use serde::Deserialize;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new().route("/for_file", get(get_for_file));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn get_for_file(query_param: Query<MyPath>) -> impl IntoResponse {
    let my_path = query_param.0;
    // I've implemented `AsRef<Path> for MyPath ` below so we don't have to use ugly
    // let id = get_icon_for_file(<PathBuf as AsRef<Path>>::as_ref(&my_path.path));
    let id = get_icon_for_file(my_path);

    format!("file id is: {id:?}")
}

// allows us to automatically deserialize and fail with 400 bad request if the key is not `path`
// with a nice message `missing field `path``
#[derive(Deserialize, Debug)]
struct MyPath {
    path: PathBuf,
}

impl AsRef<Path> for MyPath {
    fn as_ref(&self) -> &Path {
        self.path.as_ref()
    }
}
