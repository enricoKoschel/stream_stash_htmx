use crate::{
    data_source::search::SearchQuery,
    views::{components::card_collection, layouts::search_layout},
};
use maud::{Html, html};

pub fn search_page(
    search_query: &SearchQuery,
    shown_results: i32,
    total_results: i32,
    cards: &[Html],
) -> Html {
    search_layout(
        search_query,
        shown_results,
        total_results,
        html! {
            (card_collection(cards, true, false));
        },
    )
}
