pub mod control;
pub mod profile;
pub mod conference;

use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::components::header::Header;

use conference::{ConfRoute, conf_switch};
use profile::{ProfileRoute, profile_switch};
use control::{ControlRoute, control_switch};

#[derive(Clone, Routable, PartialEq)]
pub enum ConferenceRootRoute {
    #[at("/conference/conference")]
    ConferenceRoot,
    #[at("/conference/conference/*")]
    Conference,
    #[at("/conference/profile")]
    ProfileRoot,
    #[at("/conference/profile/*")]
    Profile,
    #[at("/conference/control")]
    ControlRoot,
    #[at("/conference/control/*")]
    Control,
}

#[component]
pub fn Conference() -> Html {
    let nav = use_navigator().unwrap();
    let loc = use_location().unwrap().clone();

    let handle_change = Callback::from( move |e: Event| {
        let i = e
            .target_dyn_into::<HtmlInputElement>()
            .unwrap();

        if i.value() == "conference" {
            nav.push(&ConferenceRootRoute::ConferenceRoot);
        } else if i.value() == "profile" {
            nav.push(&ConferenceRootRoute::ProfileRoot);
        } else {
            nav.push(&ConferenceRootRoute::ControlRoot);
        }
    });

    html! {
        <div class="grow mr-2">
            <Header title="Application -> Conference"></Header>
            <div class="divider my-1"></div>
            <div class="tabs tabs-border">
                <input type="radio"
                    name="conference-tab"
                    class="tab"
                    value="conference"
                    onchange={handle_change.clone()}
                    checked={loc.path().contains("conference/conference")}
                    aria-label="Conference" />
                <div class="tab-content">
                    <Switch<ConfRoute> render={conf_switch} />
                </div>
                <input type="radio"
                    name="conference-tab"
                    class="tab"
                    value="profile"
                    onchange={handle_change.clone()}
                    checked={loc.path().contains("conference/profile")}
                    aria-label="Profile" />
                <div class="tab-content">
                    <Switch<ProfileRoute> render={profile_switch} />
                </div>
                <input type="radio"
                    name="conference-tab"
                    class="tab"
                    value="control"
                    onchange={handle_change.clone()}
                    checked={loc.path().contains("conference/control")}
                    aria-label="Control" />
                <div class="tab-content">
                    <Switch<ControlRoute> render={control_switch} />
                </div>
            </div>
        </div>
    }
}

pub fn conference_switch(route: ConferenceRootRoute) -> Html {
    match route {
        ConferenceRootRoute::ConferenceRoot => html!{<Conference />},
        ConferenceRootRoute::Conference => html!{<Conference />},
        ConferenceRootRoute::ProfileRoot => html!{<Conference />},
        ConferenceRootRoute::Profile => html!{<Conference />},
        ConferenceRootRoute::ControlRoot => html!{<Conference />},
        ConferenceRootRoute::Control => html!{<Conference />},
    }
}
