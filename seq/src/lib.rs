use proc_macro::TokenStream;
use proc_macro2::Literal;
use syn::parse_macro_input;

#[proc_macro]
pub fn seq(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as SeqInput);

    input.into()
}

struct SeqInput {
    ident: syn::Ident,
    from: syn::LitInt,
    to: syn::LitInt,
    content: proc_macro2::TokenStream,
}

impl syn::parse::Parse for SeqInput {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let ident = input.parse::<syn::Ident>()?;
        input.parse::<syn::Token![in]>()?;
        let from = input.parse::<syn::LitInt>()?;
        input.parse::<syn::Token![..]>()?;
        let to = input.parse::<syn::LitInt>()?;

        let content;
        syn::braced!(content in input);

        let content = content.parse()?;

        Ok(Self {
            ident,
            from,
            to,
            content,
        })
    }
}

impl From<SeqInput> for TokenStream {
    fn from(value: SeqInput) -> Self {
        let from = value.from.base10_parse::<usize>().unwrap();
        let to = value.to.base10_parse::<usize>().unwrap();
        let mut found = false;

        let out = value.expand(value.content.clone(), Mode::ReplaceSeq, &mut found);

        if found {
            out.into()
        } else {
            (from..to)
                .map(|n| value.expand(value.content.clone(), Mode::ReplaceIdent(n), &mut found))
                .collect::<proc_macro2::TokenStream>()
                .into()
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Mode {
    ReplaceIdent(usize),
    ReplaceSeq,
}

impl SeqInput {
    fn expand(
        &self,
        input: proc_macro2::TokenStream,
        mode: Mode,
        found: &mut bool,
    ) -> proc_macro2::TokenStream {
        let mut stream = proc_macro2::TokenStream::new();
        let mut input = input.into_iter().peekable();

        while let Some(tt) = input.next() {
            match (&tt, mode) {
                (proc_macro2::TokenTree::Group(group), mode) => {
                    let content = self.expand(group.stream(), mode, found);
                    let mut new_group = proc_macro2::Group::new(group.delimiter(), content);
                    new_group.set_span(group.span());
                    stream.extend(std::iter::once(proc_macro2::TokenTree::Group(new_group)));
                }
                (proc_macro2::TokenTree::Ident(ident), Mode::ReplaceIdent(n))
                    if ident == &self.ident =>
                {
                    let mut lit = Literal::usize_unsuffixed(n);
                    lit.set_span(ident.span());
                    stream.extend(std::iter::once(lit));
                }
                (proc_macro2::TokenTree::Ident(ident), Mode::ReplaceIdent(n)) => {
                    if let Some(proc_macro2::TokenTree::Punct(punct)) = input.peek()
                        && punct.as_char() == '~'
                    {
                        // consume the tilde
                        input.next();

                        let Some(proc_macro2::TokenTree::Ident(num)) = input.next() else {
                            panic!("expected an identifier after tilde");
                        };

                        if num != self.ident {
                            panic!(
                                "Unexpected identifier after tilde: {}, expected: {}",
                                num, self.ident
                            )
                        }

                        // TODO: handle `f~N~_suffix`
                        let ident = proc_macro2::Ident::new(&format!("{ident}{n}"), ident.span());

                        stream.extend(std::iter::once(proc_macro2::TokenTree::Ident(ident)));
                    } else {
                        stream.extend(std::iter::once(tt));
                    }
                }
                (proc_macro2::TokenTree::Punct(punct), Mode::ReplaceSeq)
                    if punct.as_char() == '#' =>
                {
                    // TODO: match if let guard
                    if let Some(proc_macro2::TokenTree::Group(g)) = input.peek()
                        && g.delimiter() == proc_macro2::Delimiter::Parenthesis
                    {
                    } else {
                        stream.extend(std::iter::once(tt));
                        continue;
                    };

                    *found = true;

                    let proc_macro2::TokenTree::Group(g) = input.next().unwrap() else {
                        unreachable!()
                    };

                    let from = self.from.base10_parse::<usize>().unwrap();
                    let to = self.to.base10_parse::<usize>().unwrap();

                    let content = g.stream();

                    stream.extend(
                        (from..to)
                            .map(|n| self.expand(content.clone(), Mode::ReplaceIdent(n), found)),
                    );

                    let Some(proc_macro2::TokenTree::Punct(star)) = input.next() else {
                        panic!("expected `*` after sequence expansion")
                    };

                    if star.as_char() != '*' {
                        panic!("expected `*` after sequence expansion")
                    }
                }
                _ => stream.extend(std::iter::once(tt)),
            }
        }

        stream
    }
}
