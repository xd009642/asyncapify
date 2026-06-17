use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Data, DeriveInput, Fields, Ident, ItemFn, LitStr, Path, Result, Token, Type,
    parenthesized, parse_macro_input,
};

#[proc_macro_derive(ToSchema)]
pub fn derive_to_schema(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;

    let fields = match input.data {
        Data::Struct(data) => match data.fields {
            Fields::Named(fields) => fields.named,
            _ => {
                return quote! {
                    compile_error!("ToSchema currently supports structs with named fields only");
                }
                .into();
            }
        },
        _ => {
            return quote! {
                compile_error!("ToSchema currently supports structs only");
            }
            .into();
        }
    };

    let field_entries = fields.into_iter().map(|field| {
        let ident = field.ident.expect("named field");
        let field_name = ident.to_string();
        let ty = field.ty;
        quote! {
            (
                #field_name,
                <#ty as asyncapify::ToSchema>::schema(),
                <#ty as asyncapify::ToSchema>::required(),
            )
        }
    });

    quote! {
        impl asyncapify::ToSchema for #name {
            fn schema() -> asyncapify::schemars::Schema {
                asyncapify::object_schema(vec![#(#field_entries),*])
            }
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn channel(args: TokenStream, input: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as ChannelArgs);
    let item = parse_macro_input!(input as ItemFn);
    let fn_name = item.sig.ident.clone();
    let marker_name = channel_marker_ident(&fn_name);
    let path = args.path;
    let message = args.message;
    let kind = match args.kind {
        ChannelKind::Publish => quote!(asyncapify::OperationKind::Publish),
        ChannelKind::Subscribe => quote!(asyncapify::OperationKind::Subscribe),
    };
    let summary = optional_str(args.summary);
    let description = optional_str(args.description);

    quote! {
        #item

        #[allow(non_camel_case_types)]
        struct #marker_name;

        impl asyncapify::ChannelSpec for #marker_name {
            fn channel_item() -> asyncapify::ChannelItem {
                asyncapify::channel_item(
                    #path,
                    stringify!(#fn_name),
                    #kind,
                    <#message as asyncapify::ToMessage>::message(),
                    stringify!(#message),
                    #summary,
                    #description,
                )
            }
        }
    }
    .into()
}

#[proc_macro_derive(AsyncApi, attributes(asyncapi))]
pub fn derive_asyncapi(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    let args = match find_asyncapi_args(&input.attrs) {
        Ok(args) => args,
        Err(error) => return error.to_compile_error().into(),
    };

    let title = args.info.title;
    let version = args.info.version;
    let description = optional_str(args.info.description);
    let servers = args.servers.into_iter().map(|server| {
        let name = server.name;
        let url = server.url;
        let protocol = server.protocol;
        let protocol_version = optional_str(server.protocol_version);
        let description = optional_str(server.description);
        quote! {
            asyncapify::ServerSpec {
                name: #name,
                url: #url,
                protocol: #protocol,
                protocol_version: #protocol_version,
                description: #description,
            }
        }
    });
    let channels = args
        .channels
        .into_iter()
        .map(|channel| match single_segment_ident(&channel) {
            Some(ident) => {
                let marker = channel_marker_ident(ident);
                quote!(<#marker as asyncapify::ChannelSpec>::channel_item())
            }
            None => quote! {
                compile_error!("channels(...) currently accepts function identifiers only")
            },
        });

    quote! {
        impl asyncapify::AsyncApi for #name {
            fn asyncapi() -> asyncapify::asyncapiv3::spec::AsyncApiSpec {
                asyncapify::document(
                    #title,
                    #version,
                    #description,
                    vec![#(#servers),*],
                    vec![#(#channels),*],
                )
            }
        }
    }
    .into()
}

fn optional_str(value: Option<LitStr>) -> proc_macro2::TokenStream {
    match value {
        Some(value) => quote!(Some(#value)),
        None => quote!(None),
    }
}

fn channel_marker_ident(ident: &Ident) -> Ident {
    format_ident!("__asyncapify_channel_{}", ident)
}

fn single_segment_ident(path: &Path) -> Option<&Ident> {
    if path.leading_colon.is_none() && path.segments.len() == 1 {
        Some(&path.segments.first()?.ident)
    } else {
        None
    }
}

fn find_asyncapi_args(attrs: &[Attribute]) -> Result<ApiArgs> {
    for attr in attrs {
        if attr.path().is_ident("asyncapi") {
            return attr.parse_args();
        }
    }
    Err(syn::Error::new(
        proc_macro2::Span::call_site(),
        "missing #[asyncapi(...)] attribute",
    ))
}

struct ChannelArgs {
    path: LitStr,
    kind: ChannelKind,
    message: Type,
    summary: Option<LitStr>,
    description: Option<LitStr>,
}

enum ChannelKind {
    Publish,
    Subscribe,
}

impl Parse for ChannelArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut path = None;
        let mut kind = None;
        let mut message = None;
        let mut summary = None;
        let mut description = None;

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            if ident == "publish" {
                kind = Some(ChannelKind::Publish);
            } else if ident == "subscribe" {
                kind = Some(ChannelKind::Subscribe);
            } else {
                input.parse::<Token![=]>()?;
                if ident == "path" {
                    path = Some(input.parse()?);
                } else if ident == "message" {
                    message = Some(input.parse()?);
                } else if ident == "summary" {
                    summary = Some(input.parse()?);
                } else if ident == "description" {
                    description = Some(input.parse()?);
                } else {
                    return Err(syn::Error::new(
                        ident.span(),
                        "unsupported channel argument",
                    ));
                }
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(Self {
            path: path.ok_or_else(|| syn::Error::new(input.span(), "missing path"))?,
            kind: kind
                .ok_or_else(|| syn::Error::new(input.span(), "missing publish or subscribe"))?,
            message: message.ok_or_else(|| syn::Error::new(input.span(), "missing message"))?,
            summary,
            description,
        })
    }
}

struct ApiArgs {
    info: InfoArgs,
    servers: Vec<ServerArgs>,
    channels: Vec<Path>,
}

impl Parse for ApiArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut info = None;
        let mut servers = Vec::new();
        let mut channels = Vec::new();

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            let content;
            parenthesized!(content in input);

            if ident == "info" {
                info = Some(content.parse()?);
            } else if ident == "servers" {
                let parsed = Punctuated::<ServerArgs, Token![,]>::parse_terminated(&content)?;
                servers.extend(parsed);
            } else if ident == "channels" {
                let parsed = Punctuated::<Path, Token![,]>::parse_terminated(&content)?;
                channels.extend(parsed);
            } else {
                return Err(syn::Error::new(
                    ident.span(),
                    "unsupported asyncapi argument",
                ));
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(Self {
            info: info.ok_or_else(|| syn::Error::new(input.span(), "missing info"))?,
            servers,
            channels,
        })
    }
}

struct InfoArgs {
    title: LitStr,
    version: LitStr,
    description: Option<LitStr>,
}

impl Parse for InfoArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut title = None;
        let mut version = None;
        let mut description = None;

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            if ident == "title" {
                title = Some(input.parse()?);
            } else if ident == "version" {
                version = Some(input.parse()?);
            } else if ident == "description" {
                description = Some(input.parse()?);
            } else {
                return Err(syn::Error::new(ident.span(), "unsupported info argument"));
            }

            if input.peek(Token![,]) {
                input.parse::<Token![,]>()?;
            }
        }

        Ok(Self {
            title: title.ok_or_else(|| syn::Error::new(input.span(), "missing info title"))?,
            version: version
                .ok_or_else(|| syn::Error::new(input.span(), "missing info version"))?,
            description,
        })
    }
}

struct ServerArgs {
    name: LitStr,
    url: LitStr,
    protocol: LitStr,
    protocol_version: Option<LitStr>,
    description: Option<LitStr>,
}

impl Parse for ServerArgs {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let content;
        parenthesized!(content in input);
        let name = content.parse()?;
        content.parse::<Token![,]>()?;

        let mut url = None;
        let mut protocol = None;
        let mut protocol_version = None;
        let mut description = None;

        while !content.is_empty() {
            let ident: Ident = content.parse()?;
            content.parse::<Token![=]>()?;
            if ident == "url" {
                url = Some(content.parse()?);
            } else if ident == "protocol" {
                protocol = Some(content.parse()?);
            } else if ident == "protocol_version" {
                protocol_version = Some(content.parse()?);
            } else if ident == "description" {
                description = Some(content.parse()?);
            } else {
                return Err(syn::Error::new(ident.span(), "unsupported server argument"));
            }

            if content.peek(Token![,]) {
                content.parse::<Token![,]>()?;
            }
        }

        Ok(Self {
            name,
            url: url.ok_or_else(|| syn::Error::new(input.span(), "missing server url"))?,
            protocol: protocol
                .ok_or_else(|| syn::Error::new(input.span(), "missing server protocol"))?,
            protocol_version,
            description,
        })
    }
}
