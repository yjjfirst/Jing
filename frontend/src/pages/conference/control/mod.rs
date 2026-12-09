use yew::prelude::*;
use yew::Properties;
use yew_router::prelude::*;
use yewdux::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, PartialEq, Properties)]
pub struct ControlDetailProps {
    id: usize,
}

#[derive(Clone, Routable, PartialEq)]
pub enum ControlRoute {
    #[at("/conference/control")]
    Index,
    #[at("/conference/control/:id")]
    Get {id: usize},
}

#[component]
pub fn ControlList() -> Html {
    html! {
        <div>
            {"Control Component"}
        </div>
    }
}

#[component]
pub fn ControlDetails(props: &ControlDetailProps) -> Html {
    html! {
        <div>
            {format!("Control Details for ID: {}", props.id)}
        </div>
    }
}

pub fn control_switch(route: ControlRoute) -> Html {
    match route {
        ControlRoute::Index => html!{<ControlList />},
        ControlRoute::Get { id } => html !{<ControlDetails id={id}/>}
    }
}
