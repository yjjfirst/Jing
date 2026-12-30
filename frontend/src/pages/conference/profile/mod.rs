pub mod model;

use yew::prelude::*;
use yew::Properties;
use yew_router::prelude::*;
use yewdux::prelude::*;
use yew_icons::{Icon, IconData};

use crate::store::{alert_info, alert_error, Store};
use crate::models::Service;
use model::Profile;

use crate::components::dialog::Dialog;
use crate::components::header::Header;

#[derive(Clone, Routable, PartialEq)]
pub enum ProfileRoute {
    #[at("/conference/profile")]
    Index,
    #[at("/conference/profile/:id")]
    Get {id: usize},
}

#[derive(Clone, Properties, PartialEq)]
pub struct ProfileDetailsProps {
    #[prop_or(0)]
    pub id: usize
}

#[derive(Clone, PartialEq, Properties)]
pub struct ProfileItemProps {
    pub id: usize,
    pub name: String,
    pub description: String,
    pub ondel: Callback<usize>,
}

#[component]
pub fn ProfileListItem(props: &ProfileItemProps) -> Html {
    let loc = use_location().unwrap();
    let nav = use_navigator().unwrap();
    let dialog_ref: NodeRef = use_node_ref();
    let (store,_) = use_store::<Store>();
    let ondel = props.ondel.clone();
    let id = props.id;

    let onconfirm: Callback<bool> = Callback::from(move|_e: bool|{
        let loc = loc.clone();
        let store = store.clone();
        let ondel = ondel.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let path = format!("{}/{}", loc.path(), id);
            Service::delete(&path, store.clone().selected_domain_id)
                .await
                .unwrap();
            ondel.emit(id);
        });
    });

    let handle_del: Callback<MouseEvent> = {
        let ondel = props.ondel.clone();
        let id = props.id;
        Callback::from(move |_e: MouseEvent|{
            ondel.emit(id);
        })
    };

    html! {
        <tr>
            <td>{props.name.clone()}</td>
            <td>{props.description.clone()}</td>
            <td>
                <div class="flex justify-end">
                    <div
                        onclick={
                            let nav = nav.clone();
                            Callback::from(move |_e: MouseEvent|{
                                nav.push(&ProfileRoute::Get {id: id})
                            })
                        }
                        class="btn btn-square btn-outline btn-sm mr-1">
                        <Icon data={IconData::LUCIDE_EDIT}/>
                    </div>
                    <div
                        onclick={handle_del}
                        class="btn btn-square btn-outline btn-sm">
                        <Icon data={IconData::LUCIDE_TRASH}/>
                    </div>
                </div>
            </td>
            <Dialog
                d_ref = {dialog_ref}
                title={"Warning!"}
                contents={format!("Are you sure to delete the Queue: {}?", props.name.clone())}
                {onconfirm}
                >
            </Dialog>
        </tr>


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

    let handle_add: Callback<MouseEvent> = {
        let nav = nav.clone();
        Callback::from(move|_e: MouseEvent|{
            nav.push(&ProfileRoute::Get {id: 0});
        })
    };

    let handle_del: Callback<usize>  = {
        let profiles = profiles.clone();
        Callback::from(move | id: usize| {
            let mut new_profiles = (*profiles).clone();
            new_profiles.retain(|a| a.id != id);
            profiles.set(new_profiles);
        })
    };

    html! {
        <div class="grow mr-2">
            <table class="table table-zebra">
                <thead>
                    <tr>
                        <th>{"Name"}</th>
                        <th>{"Description"}</th>
                    </tr>
                </thead>
                <tbody>
                    {
                        profiles.iter().map(|profile|
                        html! {
                            <ProfileListItem
                                id={profile.id}
                                name={profile.name.clone()}
                                description={profile.description.clone()}
                                ondel={handle_del.clone()}
                            />
                        }
                        ).collect::<Html>()
                    }
                </tbody>
            </table>
            <div class="flex flex-row-reverse pr-4">
                <div onclick={handle_add} class="btn btn-square btn-outline btn-sm" >
                    <Icon data={IconData::LUCIDE_PLUS}/>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn ProfileDetails(props: &ProfileDetailsProps) -> Html {
    let loc = use_location().unwrap();
    let nav = use_navigator().unwrap();
    let profile = use_state(|| Profile::new());
    let (store, dispatch)= use_store::<Store>();

    {
        let store = store.clone();
        let profile = profile.clone();
        let loc = loc.clone();

        use_effect_with((), move |_| {
            let store = store.clone();
            let profile = profile.clone();
            let loc = loc.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let fetched = Service::get(loc.path(), store.selected_domain_id)
                    .await
                    .unwrap();

                profile.set(fetched);

            })

        })
    }
    html! {
        <div class="grow mt-1">
            <Header title={format!("Profile -> {}", profile.name.clone())} />
            <div class = "divider my-1"></div>
            <form class="w-full">
                <div class="pbx-grid">
                    <div class="pbx-label">{"Name"}</div>
                    <input class="pbx-input" type="text"
                        value={profile.name.clone()}
                    />
                    <div class="pbx-label">{"Description"}</div>
                    <input class="pbx-input" type="text"
                        value={profile.description.clone()}
                    />
                </div>
            </form>
        </div>
    }
}

pub fn profile_switch(route: ProfileRoute) -> Html {
    match route {
        ProfileRoute::Index => html!{<ProfileList />},
        ProfileRoute::Get { id } => html !{<ProfileDetails id={id}/>}
    }
}