use std::sync::Arc;

use axum::http::{HeaderValue, Method, header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE}};
use axum::Router;
use dotenv::dotenv;
// use router::create_router;
use sqlx::postgres::PgPoolOptions;
use tokio_cron_scheduler::{Job, JobScheduler};
use tower_http::cors::CorsLayer;
use tracing_subscriber::filter::LevelFilter;

use crate::{config::Config, db::{DBClient, UserExt}};

mod config;
mod models;
mod dtos;
mod error;
mod db;
mod middleware;

mod utils;
mod handler;

#[derive(Debug, Clone)]
pub struct AppState{
    pub env: Config,
    pub db_client: DBClient
}

#[tokio::main]
async fn main(){
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::DEBUG)
        .init();

    dotenv().ok();
    let config = Config::init();
    let pool = match PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await{
            Ok(pool) => {
                println!("The database connected successfully");
                pool
            }
            Err(err) => {
                println!("The database is not connected, error occured");
                std::process::exit(1);
            }
        };

    let cors = CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE])
        .allow_credentials(true)
        .allow_methods([Method::POST, Method::GET, Method::PUT]);

    let db_client = DBClient::new(pool);
    let app_state = AppState{
        env: config.clone(),
        db_client: db_client.clone()
    };
    
    let sched = JobScheduler::new().await.unwrap();
    let job = Job::new_async("0 0 * * * *", {
        move |_, _| {
            let db_client = db_client.clone();
            Box::pin(async move{
                println!("Running the task to clean up expired files");
                //ini dari db.rs
                if let Err(err) = db_client.delete_expired_files().await{
                    eprint!("Error occured when deleting files, {:?}", err);
                }
                else{
                    println!("The expired files deleted successfully.");
                }
            })
        }
    }).unwrap();

    sched.add(job).await.unwrap();

    tokio::spawn(async move{
        sched.start().await.unwrap();
    });

    // let app = create_router(Arc::new(app_state.clone())).layer(cors.clone());

    println!(
        "{}",
        format!("Server is running on http://localhost:{}", config.port)
    );
    
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", &config.port))
    .await.unwrap();

    // axum::serve(listener, app)
    //     .await
    //     .unwrap();
}

