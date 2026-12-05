mod app;

pub mod config {
    mod cors;
    mod database;
    pub mod services;
}

mod console;

pub mod events;
pub mod listeners;

pub mod http {
    pub mod handlers {
        pub mod docs;
    }
    pub mod problem;
}

pub mod models;
pub mod openapi;

pub mod routes {
    pub mod api;
    pub mod channels;
    pub mod docs;
    pub mod system;
}

#[path = "../database/seeders.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
