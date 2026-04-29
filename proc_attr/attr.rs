extern crate proc_macro;
extern crate syn;
extern crate quote;
use proc_macro::TokenStream;
use quote::quote;
#[proc_macro_attribute]
pub fn replace_func(_args: TokenStream, _input: TokenStream) -> TokenStream {
    let out = quote!{
		fn log()
		{
            println!("function: YO"); //REPLACE FUNCTION LOG
		}
    };
    out.into()
}
