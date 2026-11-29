use axum::{
    http::StatusCode,
    Json,
    extract::{Path},
    routing::{get, post, delete},
    Router,
    response::{IntoResponse, Response},
};
use std::sync::Arc;
use serde::{Serialize,Deserialize};
use sqlx::{SqlitePool,Row};

#[derive(Serialize, Deserialize)]
struct Task {
    #[serde(default)]
    id: u32,
    desc: String,
    #[serde(default)]
    completed: bool,
}

struct AppState {
    db: SqlitePool,
}
async fn get_task(Path(task_id): Path<String>, state: Arc<AppState>) ->Response{
    let result = sqlx::query("SELECT id, \"desc\", completed FROM tasks WHERE id = ?")
    .bind(task_id)
    .fetch_optional(&state.db)
    .await;
    match result{
        Ok(Some(row))=>{
            let t= Task{
                id: row.get("id"),
                desc: row.get("desc"),
                completed: row.get("completed"),
            };
            (StatusCode::OK, Json(t)).into_response()
        }
        Ok(None)=>{
            StatusCode::NOT_FOUND.into_response()
            }
        Err(e)=>{
            eprintln!("Erreur SQL:{}",e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
async fn create_task(Json(payload): Json<Task>, state: Arc<AppState>) -> Response{
    let create_table=sqlx::query("INSERT INTO tasks (\"desc\",completed) VALUES (?,?)")
    .bind(&payload.desc)
    .bind(false)
    .execute(&state.db)
    .await;
    match create_table{
        Ok(_)=>{
            StatusCode::CREATED.into_response()
            }
        Err(e)=>{
            eprintln!("Erreur SQL:{}",e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
}
async fn complete_task(Path(task_id): Path<String>, state: Arc<AppState>) -> Response{
    let result = sqlx::query("UPDATE tasks SET completed = true WHERE id = ? RETURNING id, \"desc\", completed")
    .bind(task_id)
    .fetch_optional(&state.db)
    .await;
    match result{
        Ok(Some(row))=>{
            let t= Task{
                id: row.get("id"),
                desc: row.get("desc"),
                completed: row.get("completed"),
            };
            (StatusCode::OK, Json(t)).into_response()
        }
        Ok(None)=>{
            StatusCode::NOT_FOUND.into_response()
            }
        Err(e)=>{
            eprintln!("Erreur SQL:{}",e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
async fn delete_task(Path(task_id): Path<String>, state: Arc<AppState>) -> Response{
    let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
    .bind(task_id)
    .execute(&state.db)
    .await;
    match result{
        Ok(_)=>{
            StatusCode::NO_CONTENT.into_response()
            }
        Err(e)=>{
            eprintln!("Erreur SQL:{}",e);
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[tokio::main]
async fn main() {
    let db = SqlitePool::connect("sqlite:tasks.db?mode=rwc").await.unwrap();
    sqlx::query("CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, \"desc\" TEXT NOT NULL, completed BOOLEAN NOT NULL)")
    .execute(&db).await.unwrap();
    let shared_state = Arc::new(AppState {db});

    let app = Router::new()
    .route(
        "/tasks",
        post({
            let shared_state = Arc::clone(&shared_state);
            move |body| create_task(body, shared_state)
        }),
    )
    .route(
        "/tasks/{id}",
        get({
            let shared_state = Arc::clone(&shared_state);
            move |path| get_task(path, shared_state)
        }),
    )
    .route(
        "/tasks/{id}",
        post({
            let shared_state = Arc::clone(&shared_state);
            move |path| complete_task(path, shared_state)
        }),
    )
    .route(
        "/tasks/{id}",
        delete({
            let shared_state = Arc::clone(&shared_state);
            move |path| delete_task(path, shared_state)
        }),
    );
    
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}