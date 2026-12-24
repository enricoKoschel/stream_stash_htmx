use crate::views::components::{error_modal, revoke_failed_modal};
use maud::{DOCTYPE, Html, html};

pub fn page_title(title: Option<&str>) -> Html {
    html! {
        @if let Some(title) = title {
            title { (title) " - Stream Stash"; }
        } @else {
            title { "Stream Stash"; }
        }
    }
}

pub fn base_layout(title: Option<&str>, google_client_id: &str, children: Html) -> Html {
    html! {
        (DOCTYPE);
        html {
            head {
                script src="/static/htmx.min.js" {}
                link rel="stylesheet" href="/static/styles.css";
                link rel="manifest" href="/static/manifest.webmanifest";
                meta
                    name="viewport"
                    content="width=device-width,
                             height=device-height,
                             initial-scale=1.0";

                link
                    rel="icon"
                    type="image/png"
                    sizes="128x128"
                    href="/static/icons/favicon-128x128.png";
                link
                    rel="apple-touch-icon"
                    sizes="180x180"
                    href="/static/icons/apple-touch-icon.png";
                link
                    rel="icon"
                    type="image/png"
                    sizes="96x96"
                    href="/static/icons/favicon-96x96.png";
                link
                    rel="icon"
                    type="image/png"
                    sizes="32x32"
                    href="/static/icons/favicon-32x32.png";
                link
                    rel="icon"
                    type="image/png"
                    sizes="16x16"
                    href="/static/icons/favicon-16x16.png";
                link
                    rel="icon"
                    type="image/svg"
                    href="/static/logos/StreamStashNoText.svg";
                link
                    rel="icon"
                    type="image/ico"
                    href="/static/favicon.ico";

                meta name="google-client-id" content=(google_client_id);

                (page_title(title));

                // Close dropdowns when clicking/tapping outside of them
                script {
                    (Html::from_already_escaped(r#"
                        document.addEventListener("click", (event) => {
                            if (event.target instanceof Element
                                && event.target.closest("details.dropdown"))
                            {
                                return;
                            }
                            document
                                .querySelectorAll("details.dropdown[open]")
                                .forEach((dropdown) => {
                                    dropdown.removeAttribute("open");
                                });
                        });
                    "#.to_string()));
                }

                // Has to be at the bottom and without async or defer
                // Otherwise a red background appears while loading
                script src="/static/google-sign-in.js" {}
                script src="https://accounts.google.com/gsi/client" {}
            }
            body hx-boost="true" hx-target="#main-content" hx-indicator="body" {
                noscript class="text-6xl flex justify-center items-center
                                w-screen h-screen text-center"
                {
                    "This site requires JavaScript to function.
                    Please enable JavaScript in your browser settings.";
                }
                div id="main-content" class="noscript:hidden" {
                    (children);
                }

                (error_modal());
                (revoke_failed_modal());
            }
        }
    }
}
