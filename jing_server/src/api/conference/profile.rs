use actix_web::{web, Responder};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Profile {
    pub id: i32,
    pub name: String,
    pub description: String,
}

pub async fn index() -> impl Responder {
    let profiles = jing_lib::conference::profile::list().unwrap();
    web::Json(profiles.iter().map(|p| Profile {
        id: p.id,
        name: p.name.clone(),
        description: p.description.clone(),
    }).collect::<Vec<Profile>>())
}