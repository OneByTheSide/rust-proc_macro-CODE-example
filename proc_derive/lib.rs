extern crate proc_macro;
extern crate syn;
extern crate quote;
use proc_macro::TokenStream;
use quote::quote;

#[proc_macro_derive(HellMacro)]
pub fn derive_func(_input: TokenStream) -> TokenStream
{
	let output = quote!{
		impl HellMacro for A
		{
			fn welcome()
			{
				println!("cascasc");
			}
		}
	};
	output.into()
}
