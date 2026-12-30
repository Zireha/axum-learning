use tokio::net::TcpListener;
use axum::Router;
use axum::routing::{get, post};

async fn get_users() -> String {
    String::from("user1, user2, user3, user4")
}

async fn get_profile() -> String {
    String::from("user 1")
}

#[tokio::main]
async fn main() {

    // grouping route
    let app_route = Router::new()
        .route("/", get(get_users))
        .route("/profile", post(get_profile))
        ;

    let app = Router::new()
        .nest("/v1/users", app_route);

    //     define listener
    let listener = TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap()
}
