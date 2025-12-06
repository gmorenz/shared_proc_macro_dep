extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro]
pub fn mactwo(_item: TokenStream) -> TokenStream {
    format!("fn mactwo_is() -> u32 {{ {} }}", shared_dep::get_count()).parse().unwrap()
}