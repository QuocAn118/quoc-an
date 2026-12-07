#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::{Router, http::header};
    use leptos::prelude::*;
    use leptos_axum::{LeptosRoutes, generate_route_list};
    use tower_http::{compression::CompressionLayer, set_header::SetResponseHeaderLayer};
    use united_carriers::app::{App, shell};

    let conf = get_configuration(None).expect("LEPTOS_OUTPUT_NAME must be set at build time");
    let options = conf.leptos_options;
    let addr = options.site_addr;

    // no router in the app, so this yields just "/" (and sets up Leptos' async executor)
    let routes = generate_route_list(App);
    let app = Router::new()
        .leptos_routes(&options, routes, {
            let options = options.clone();
            move || shell(options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(options)
        // file names carry no hash, so browsers must revalidate (cheap 304s) or they'd keep old pages
        // shortcut: images/frames revalidate too, give /sites/ a long max-age if that ever shows up in profiles
        .layer(SetResponseHeaderLayer::if_not_present(header::CACHE_CONTROL, header::HeaderValue::from_static("no-cache")))
        .layer(CompressionLayer::new());

    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind");
    println!("listening on http://{addr}");
    axum::serve(listener, app.into_make_service()).await.expect("serve");
}

#[cfg(not(feature = "ssr"))]
fn main() {}
