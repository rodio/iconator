use std::path::PathBuf;

use axum::{Router, extract::Query, response::IntoResponse, routing::get};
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
    format!("file path is: {:?}", query_param.path)
}

// allows us to automatically deserialize and fail with 400 bad request if the key is not `path`
// with a nice message `missing field `path``
#[derive(Deserialize, Debug)]
struct MyPath {
    path: PathBuf,
}
