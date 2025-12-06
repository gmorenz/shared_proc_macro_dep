extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro]
pub fn macone(_item: TokenStream) -> TokenStream {
    format!("fn macone_is() -> u32 {{ {} }}", shared_dep::get_count()).parse().unwrap()
}