use actix_web::{web, Responder};
use serde::{Serialize, Deserialize};
use jing_lib::conference::profile;

#[derive(Serialize, Deserialize)]
pub struct Profile {
    pub id: i32,
    pub name: String,
    pub description: String,
}

pub async fn index() -> impl Responder {
    let profiles = profile::list().unwrap();
    web::Json(profiles.iter().map(|p| Profile {
        id: p.id,
        name: p.name.clone(),
        description: p.description.clone(),
    }).collect::<Vec<Profile>>())
}

pub async fn get(path: web::Path<(i32, i32)>) -> impl Responder {
    let (_, id) = path.into_inner();
    let profile = profile::get(id).unwrap();

    web::Json(Profile {
        id: profile.id,
        name: profile.name.clone(),
        description: profile.description.clone(),
    })
}
