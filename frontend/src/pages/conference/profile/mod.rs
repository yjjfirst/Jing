pub mod model;

use yew::prelude::*;
use yew::Properties;
use yew_router::prelude::*;
use yewdux::prelude::*;
use yew_icons::{Icon, IconData};

use crate::store::{alert_info, alert_error, Store};
use crate::models::Service;
use model::Profile;

#[derive(Clone, Routable, PartialEq)]
pub enum ProfileRoute {
    #[at("/conference/profile")]
    Index,
    #[at("/conference/profile/:id")]
    Get {id: usize},
}

#[derive(Clone, PartialEq, Properties)]
pub struct ProfileDetailProps {
    id: usize,
}

#[component]
pub fn ProfileDetails(props: &ProfileDetailProps) -> Html {
    html! {
        <div>
            {format!("Profile Details for ID: {}", props.id)}
        </div>
    }
}

#[component]
pub fn ProfileList() -> Html {
    let loc = use_location().unwrap().clone();
    let nav = use_navigator().unwrap();
    let (store,_) = use_store::<Store>();
    let profiles = use_state(|| Vec::new());

    {
        let profiles = profiles.clone();
        use_effect_with((), move |_| {
            let profiles = profiles.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let fetched: Vec<Profile> =
                    Service::index(loc.path(), store.selected_domain_id.clone())
                        .await
                        .unwrap();
                profiles.set(fetched);
            });
        });
    }

    html! {
        <div>
            {"Profile Component"}
        </div>
    }
}

pub fn profile_switch(route: ProfileRoute) -> Html {
    match route {
        ProfileRoute::Index => html!{<ProfileList />},
        ProfileRoute::Get { id } => html !{<ProfileDetails id={id}/>}
    }
}