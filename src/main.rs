use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = Router::new();

//     define listener
    let listener = TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(app, listener).await.unwrap()
}
