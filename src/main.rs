use std::env;
use std::sync::Arc;
use tokio::net::TcpListener;
use axum::Router;
use axum::routing::{get, post};
use axum::http::StatusCode;
use axum::extract::{Path, Query, Json, State};
use serde::{Deserialize, Serialize};
use axum::response::{IntoResponse, AppendHeaders};
use dotenv::dotenv;
use tokio::sync::Mutex;
use sqlx::MySqlPool;


// below is examples of handlers with no parameters.
// basic handlers for post, get requests
//
// async fn get_users() -> String {
//     String::from("user1, user2, user3, user4")
// }
//
// async fn get_profile() -> String {
//     String::from("user 1")
// }

// =============================================================================
// here is an example of handlers with parameter extractor
// import Path from axum::extract::Path
// with format inside the params => Path({arg}): Path<DataType>)
// async fn detail_user(Path(id): Path<String>) -> String {
//     format!("UID for user with id {}", id)
// }

// ===========================================================================
// this one is an example of query parameter extractor
// we create the Pagination struct, and we use it inside the handlers
// #[derive(Deserialize)]
// struct Pagination {
//     page: u32,
//     size: u32,
// }
//
async fn index_user(State(app_state): State<AppState>) -> Json<Vec<User>> {

    let users = app_state.users.lock().await;
    Json(users.clone())

    // format!("showing user data at page: {} with size of {} data", pagination.page, pagination.size)
}

// =========================================================
// last one of the extractor is the body request extractor
// the axum::response::IntoResponse is needed in this process
#[derive(Deserialize, Serialize, Clone)]
struct User {
    name: String,
    email: String,
}

async fn detail_user(
    State(app_state): State<AppState>,
    Path(id): Path<String>
) -> impl IntoResponse {

    let (version, ): (i32, ) = sqlx::query_as(
        "SELECT 1 as VERSION"
    )
    .fetch_one(&app_state.db)
        .await
        .expect("failed to test connection");

    format!("version returned: {}", version)
    // (
    //     StatusCode::FOUND,
    //     AppendHeaders(
    //         [
    //             ("x-api-ver", "v1"),
    //             ("x-api-by", "zrh")
    //         ]
    //     ),
    //     Json(User {
    //         name: format!("User {}", id),
    //         email: format!("email@example.com")
    //     })
    // )
}

async fn create_user(
    State(app_state): State<AppState>, Json(payload): Json<User> ) -> impl IntoResponse {
    //________________________________________________________________^^^^^^^^^^___________
    let mut users = app_state.users.lock().await;
    users.push(payload)
    // (StatusCode::CREATED, format!("User {} created with email {}", payload.name, payload.email))
}

// method below will return as same as method above
async fn create_user_with_impl(Json(payload): Json<User>) -> impl IntoResponse {

    (StatusCode::CREATED, format!("User {} created with email {}", payload.name, payload.email))
}

// saving state of app
#[derive(Clone)]
struct AppState {
    // Arc allows us to clone the state by sharing ownership of the same data
    // across multiple threads, while Mutex ensures thread-safe mutable access.
    // (ID) Gampangnya tuh ini biar bisa dipake multi-thread, kalo thread 1 masih make berarti
    // thread 2 ampe thread 1 selesai disini gitu
    users: Arc<Mutex<Vec<User>>>,
//  db
    db: MySqlPool
}

#[tokio::main]
async fn main() {

    dotenv().ok();

    let db_url = env::var("DATABASE_URL")
        .expect("DB URL must be set");

    // connect to MySql DB
    let db_pool = MySqlPool::connect(&db_url)
        .await
        .expect("Couldn't connect to MYSQL DB");

    // grouping route
    // let app_route = Router::new()
    //     .route("/", get(get_users))
    //     .route("/profile", post(get_profile))
    //     ;

    let app_state = AppState {
        users: Arc::new(Mutex::new(Vec::new())),
        db: db_pool,
    };

    let app = Router::new()
        // .route("/users/{id}", get(detail_user))
        .route("/users", get(index_user))
        .route("/users", post(create_user))
        .route("/users/{id}", get(detail_user))
        .with_state(app_state)
        ;
    // .nest("/v1/users", app_route); << nest all route from app_route above

    //     define listener
    let listener = TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap()
}
