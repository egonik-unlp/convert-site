// use axum::response::Result;
//
use leptos::prelude::*;
use leptos::{
    ev::SubmitEvent,
    html,
    // tachys::{html::node_ref::node_ref, renderer::dom::Node},
};
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};
use serde::{Deserialize, Serialize};
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct RustResponse {
    pub name: String,
    pub album: String,
    pub artist: String,
}
#[cfg(feature = "ssr")]
pub mod ssr {
    pub use convert_ffi::{query_song_safe, Query};
}

#[server]
async fn fetch_track_name(
    track_name: String,
    track_artist: String,
    track_album: String,
) -> Result<RustResponse, ServerFnError> {
    use self::ssr::*;
    let query = Query::new(
        track_name.as_str(),
        track_album.as_str(),
        track_artist.as_str(),
    );
    let response = query_song_safe(query);

    let response2 = crate::app::RustResponse {
        name: response.name,
        album: response.album,
        artist: response.artist,
    };
    return Ok(response2);
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/convert-v2.css" />

        // sets the document title
        <Title text="Welcome to Leptos" />

        // content for this welcome page
        <Router>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=StaticSegment("") view=HomePage />
                </Routes>
            </main>
        </Router>
        <SearchBox />
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    // Creates a reactive value to update the button
    let count = RwSignal::new(0);
    let on_click = move |_| *count.write() += 1;

    view! {
        <h1>"Welcome to Leptos!"</h1>
        <button on:click=on_click>"Click Me: " {count}</button>
    }
}
#[component]
fn SearchBox() -> impl IntoView {
    let (track, set_track) = signal("".to_owned());
    let track_node_ref: NodeRef<html::Input> = NodeRef::new();
    let (album, set_album) = signal("".to_owned());
    let album_node_ref: NodeRef<html::Input> = NodeRef::new();
    let (artist, set_artist) = signal("".to_owned());
    let artist_node_ref: NodeRef<html::Input> = NodeRef::new();
    let search = Action::new(|(tr, al, ar): &(String, String, String)| {
        let (tr, al, ar) = (tr.clone(), ar.clone(), al.clone());
        async move { fetch_track_name(tr, ar, al).await }
    });
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let value_track = track_node_ref.get().expect("track should be set").value();
        // set_track.set(value_track);

        let value_album = album_node_ref.get().expect("album should be set").value();
        // set_album.set(value_album);

        let value_artist = artist_node_ref.get().expect("artist should be set").value();
        // set_artist.set(value_artist);
        search.dispatch((value_track, value_album, value_artist));
    };

    // let response = spawn_local(async {
    //     let response = fetch_track_name(track.get(), artist.get(), album.get())
    //         .await
    // .unwrap();
    // set_response.set(response);
    // });
    view! {
        <form on:submit=on_submit>
            <input type="text" value=track node_ref=track_node_ref />

            <input type="text" value=album node_ref=album_node_ref />

            <input type="text" value=artist node_ref=artist_node_ref />
            <input type="submit" value="Submit" />
        </form>
        <div>
            <p>"Track es :" {track}</p>
            <p>"Artist es: "{artist}</p>
            <p>"album es  "{album}</p>

        </div>
        {move || match search.value().get() {
            None => {
                view! {
                    <div>
                        <p>"Nothing here yet"</p>
                    </div>
                }
                    .into_any()
            }
            Some(Ok(response)) => {
                view! {
                    <div>
                        <p>{response.artist}</p>
                        <p>{response.album}</p>
                        <p>{response.name}</p>
                    </div>
                }
                    .into_any()
            }
            Some(Err(_e)) => {
                view! {
                    <div>
                        <p>"ERROR "</p>
                    </div>
                }
                    .into_any()
            }
        }}
    }
}
