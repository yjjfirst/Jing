use yew::prelude::*;
use yew::Properties;
use yew_router::prelude::*;
use yewdux::prelude::*;
use yew_icons::{Icon, IconData};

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