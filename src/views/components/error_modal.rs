use maud::{Html, html};

pub fn error_modal() -> Html {
    html! {
        dialog id="error-modal" class="modal" {
            div class="modal-box flex flex-col gap-4" {
                h3 class="font-bold text-2xl text-error" { "Error"; }
                p id="error-modal-message" class="text-lg" {
                    "An error occurred while processing your request.";
                }
                div class="modal-action" {
                    button
                        class="btn btn-primary w-full sm:text-lg"
                        onclick="document.getElementById('error-modal').close()"
                    {
                        "Close";
                    }
                }
            }
            // Hidden form, closes the dialog when pressing outside it
            form method="dialog" class="modal-backdrop" {
                button {}
            }
        }

        script src="/static/error-modal-setup.js" {}
    }
}
