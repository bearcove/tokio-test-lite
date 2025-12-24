//! Lightweight async test macro for tokio without syn
//!
//! Provides `#[tokio_test_lite::test]` as a replacement for `#[tokio::test]`
//! without depending on tokio-macros (which pulls in syn).
//!
//! # Example
//!
//! ```ignore
//! #[tokio_test_lite::test]
//! async fn my_test() {
//!     assert_eq!(2 + 2, 4);
//! }
//! ```

use proc_macro::TokenStream;
use quote::quote;

/// Attribute macro that wraps async test functions with a tokio runtime
///
/// This replaces `#[tokio::test]` without depending on tokio-macros (which pulls in syn).
/// Each test creates its own single-threaded runtime.
///
/// # Example
///
/// ```ignore
/// #[tokio_test_lite::test]
/// async fn my_test() {
///     assert_eq!(2 + 2, 4);
/// }
/// ```
#[proc_macro_attribute]
pub fn test(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let tokens: Vec<proc_macro::TokenTree> = item.into_iter().collect();

    // Find the function name - look for 'fn' keyword, then get next identifier
    let fn_pos = tokens
        .iter()
        .position(|tt| matches!(tt, proc_macro::TokenTree::Ident(id) if id.to_string() == "fn"));

    let fn_pos = match fn_pos {
        Some(pos) => pos,
        None => {
            return quote! {
                compile_error!("tokio_test_lite::test can only be used on functions");
            }
            .into();
        }
    };

    // Get function name (next ident after 'fn')
    let fn_name_pm1 = match tokens.get(fn_pos + 1) {
        Some(proc_macro::TokenTree::Ident(name)) => name.clone(),
        _ => {
            return quote! {
                compile_error!("Expected function name after 'fn'");
            }
            .into();
        }
    };
    let fn_name = proc_macro2::Ident::new(&fn_name_pm1.to_string(), proc_macro2::Span::call_site());

    // Find the function body (the last Group token should be the body)
    let body_idx = tokens
        .iter()
        .rposition(|tt| matches!(tt, proc_macro::TokenTree::Group(_)));

    let body: proc_macro2::TokenStream = match body_idx {
        Some(idx) => {
            if let proc_macro::TokenTree::Group(g) = &tokens[idx] {
                g.stream().into()
            } else {
                return quote! {
                    compile_error!("Expected function body");
                }
                .into();
            }
        }
        None => {
            return quote! {
                compile_error!("Expected function body");
            }
            .into();
        }
    };

    // Find return type if present (look for '->' between params and body)
    let arrow_pos = tokens
        .iter()
        .position(|tt| matches!(tt, proc_macro::TokenTree::Punct(p) if p.as_char() == '-'));

    let return_type: proc_macro2::TokenStream = if let Some(arrow_idx) = arrow_pos {
        // Check if next char is '>'
        if let Some(proc_macro::TokenTree::Punct(p)) = tokens.get(arrow_idx + 1) {
            if p.as_char() == '>' {
                // Collect tokens from '->' to body (inclusive of '->')
                if let Some(body_idx) = body_idx {
                    let ret_tokens: Vec<_> = tokens[arrow_idx..body_idx].to_vec();
                    ret_tokens.into_iter().collect::<proc_macro::TokenStream>().into()
                } else {
                    proc_macro2::TokenStream::new()
                }
            } else {
                proc_macro2::TokenStream::new()
            }
        } else {
            proc_macro2::TokenStream::new()
        }
    } else {
        proc_macro2::TokenStream::new()
    };

    // Generate the wrapper - use fully qualified path to avoid recursion
    let output = quote! {
        #[::core::prelude::rust_2021::test]
        fn #fn_name() {
            // Helper trait to handle both () and Result<T, E> return types
            trait TestResult {
                fn into_test_result(self);
            }

            impl TestResult for () {
                fn into_test_result(self) {}
            }

            impl<T, E: ::core::fmt::Debug> TestResult for ::core::result::Result<T, E> {
                fn into_test_result(self) {
                    self.unwrap();
                }
            }

            async fn inner() #return_type {
                #body
            }

            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(inner()).into_test_result();
        }
    };

    output.into()
}
