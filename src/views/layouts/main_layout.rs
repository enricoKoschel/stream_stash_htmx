use crate::data_source::MediaType;
use crate::views::components::main_footer;
use crate::views::components::main_navbar;
use maud::{Html, html};

pub fn main_layout(children: Html) -> Html {
    main_layout_with_media_type(children, None)
}

pub fn main_layout_with_media_type(children: Html, selected_media_type: Option<MediaType>) -> Html {
    html! {
        (main_navbar(None, selected_media_type));
        // Padding for the navbar and footer
        div class="px-4 pt-14 sm:pt-20 pb-14 sm:pb-18" {
            (children);
        }
        (main_footer());
    }
}
