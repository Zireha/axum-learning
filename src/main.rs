use axum::extract::State;
use axum::{Json, Router};
use dotenv::dotenv;
use serde::{Deserialize, Serialize};
use sqlx::{query, query_as, MySqlPool};
use std::env;
use axum::http::StatusCode;
use axum::routing::post;
use tokio::net::TcpListener;

// saving state of app
#[derive(Clone)]
struct AppState {
    db: MySqlPool,
}

#[derive(Serialize)]
struct Task {
    id: i32,
    title: String,
    completed: bool,
}

#[derive(Deserialize)]
struct CreateTask {
    title: String,
}

async fn create_task(State(app_state): State<AppState>, Json(payload): Json<CreateTask>) -> Result<Json<Task>, (StatusCode, String)> {
    let data = query("INSERT INTO tasks (title) values (?)")
        .bind(&payload.title)
        .execute(&app_state.db)
        .await
        .map_err(|e| {
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to save task".to_string())
        })?;

    let id = i32::try_from(data.last_insert_id()).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // still error in this line, consider changing the db to pgql
    let result = query_as!(Task,
        r#"SELECT id, title AS "title"!, completed AS "completed!: bool" FROM tasks WHERE id =?"#,
        id
    )
        .fetch_one(&app_state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(result))
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let db_url = env::var("DATABASE_URL").expect("DB URL must be set");

    // connect to MySql DB
    let db_pool = MySqlPool::connect(&db_url)
        .await
        .expect("Couldn't connect to MYSQL DB");

    let app_state = AppState { db: db_pool };

    let app = Router::new()
        .route("/tasks", post(create_task))
        .with_state(app_state)
        ;

    //     define listener
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap()
}
