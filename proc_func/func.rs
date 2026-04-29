extern crate proc_macro;
extern crate syn;
extern crate quote;
use proc_macro::TokenStream;
use syn::{parse_macro_input,LitInt};
use quote::quote;

#[proc_macro]
pub fn getival(input: TokenStream) -> TokenStream
{
	let lit = parse_macro_input!(input as LitInt);
	let val = lit.base10_parse::<i32>().expect("NOT i32");
	let out = quote!{
		#val
	};
	out.into()
}
