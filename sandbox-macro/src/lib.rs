use proc_macro::TokenStream;
use syn::parse::Parser;
use quote::quote;
use syn::{parse_macro_input, ItemFn, Expr, ExprArray, Meta, MetaNameValue, punctuated::Punctuated, Token};

#[proc_macro_attribute]
pub fn sandboxed(args: TokenStream, input: TokenStream) -> TokenStream {
    // 解析 #[sandboxed(read = ["..."], write = ["..."])]
    let mut read_paths: Vec<String> = Vec::new();
    let mut write_paths: Vec<String> = Vec::new();

    let parser = Punctuated::<Meta, Token![,]>::parse_terminated;
    let parsed = parser.parse(args).expect(
        "invalid args, expected: #[sandboxed(read = [\"...\"], write = [\"...\"])]"
    );

    for meta in parsed {
        if let Meta::NameValue(MetaNameValue { path, value, .. }) = meta {
            let key = path.get_ident().map(|i| i.to_string());
            if let (Some(key), Expr::Array(ExprArray { elems, .. })) = (key, &value) {
                let paths: Vec<String> = elems.iter().filter_map(|e| {
                    if let Expr::Lit(l) = e {
                        if let syn::Lit::Str(s) = &l.lit { return Some(s.value()); }
                    }
                    None
                }).collect();
                match key.as_str() {
                    "read" => read_paths = paths,
                    "write" => write_paths = paths,
                    _ => panic!("unknown arg: {}", key),
                }
            }
        }
    }

    let func = parse_macro_input!(input as ItemFn);
    let sig = &func.sig;
    let block = &func.block;
    let attrs = &func.attrs;
    let vis = &func.vis;

    let reads = read_paths.iter().map(|s| quote!(#s));
    let writes = write_paths.iter().map(|s| quote!(#s));

    let expanded = quote! {
        #(#attrs)*
        #vis #sig {
            ::mini_sandbox::sandboxed(
                &[#(#reads),*],
                &[#(#writes),*],
                || #block
            )
        }
    };

    TokenStream::from(expanded)
}
