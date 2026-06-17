pub use asyncapiv3;
pub use schemars;

#[cfg(feature = "macros")]
pub use asyncapify_gen::{AsyncApi, ToSchema, channel};

use asyncapiv3::spec::channel::Channel;
use asyncapiv3::spec::common::{Either, RefOr, ReferenceObject};
use asyncapiv3::spec::component::Components;
use asyncapiv3::spec::info::Info;
use asyncapiv3::spec::message::Message;
use asyncapiv3::spec::operation::{Operation, OperationAction};
use asyncapiv3::spec::server::Server;
use std::collections::HashMap;

pub mod html;

pub trait AsyncApi {
    fn asyncapi() -> asyncapiv3::spec::AsyncApiSpec;

    fn to_json() -> serde_json::Result<String> {
        serde_json::to_string(&Self::asyncapi())
    }

    fn to_pretty_json() -> serde_json::Result<String> {
        serde_json::to_string_pretty(&Self::asyncapi())
    }
}

pub trait ToSchema {
    fn schema() -> schemars::Schema;

    fn required() -> bool {
        true
    }
}

pub trait ToMessage {
    fn message() -> Message;
}

impl<T> ToMessage for T
where
    T: ToSchema,
{
    fn message() -> Message {
        serde_json::from_value(serde_json::json!({
            "payload": T::schema(),
            "contentType": "application/json",
            "name": short_type_name::<T>(),
        }))
        .expect("asyncapify generated an invalid AsyncAPI v3 message")
    }
}

pub trait ChannelSpec {
    fn channel_item() -> ChannelItem;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationKind {
    Publish,
    Subscribe,
}

impl OperationKind {
    fn action(self) -> OperationAction {
        match self {
            OperationKind::Publish => OperationAction::Send,
            OperationKind::Subscribe => OperationAction::Receive,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServerSpec {
    pub name: &'static str,
    pub url: &'static str,
    pub protocol: &'static str,
    pub protocol_version: Option<&'static str>,
    pub description: Option<&'static str>,
}

pub struct ChannelItem {
    pub address: &'static str,
    pub operation_id: &'static str,
    pub kind: OperationKind,
    pub message: Message,
    pub message_name: &'static str,
    pub summary: Option<&'static str>,
    pub description: Option<&'static str>,
}

pub fn document(
    title: &str,
    version: &str,
    description: Option<&str>,
    servers: impl IntoIterator<Item = ServerSpec>,
    channels: impl IntoIterator<Item = ChannelItem>,
) -> asyncapiv3::spec::AsyncApiSpec {
    let mut server_map = HashMap::new();
    for spec in servers {
        server_map.insert(
            spec.name.to_owned(),
            Either::Right(Server {
                host: spec.url.to_owned(),
                protocol: spec.protocol.to_owned(),
                protocol_version: spec.protocol_version.map(str::to_owned),
                description: spec.description.map(str::to_owned),
                pathname: None,
                title: None,
                summary: None,
                variables: HashMap::new(),
                security: Vec::new(),
                tags: Vec::new(),
                external_docs: None,
                bindings: None,
            }),
        );
    }

    let mut channel_map = HashMap::new();
    let mut operation_map = HashMap::new();

    for item in channels {
        let channel_key = channel_key(item.address);
        let message_key = message_key(item.message_name);
        let message_ref = ReferenceObject::new_channel_message(&channel_key, &message_key);

        if let Some(existing) = channel_map.get_mut(&channel_key) {
            merge_channel(existing, &message_key, item.message);
        } else {
            let mut messages = HashMap::new();
            messages.insert(message_key.clone(), Either::Right(item.message));
            channel_map.insert(
                channel_key.clone(),
                Either::Right(Channel {
                    address: Some(item.address.to_owned()),
                    messages,
                    title: None,
                    summary: None,
                    description: None,
                    servers: Vec::new(),
                    parameters: HashMap::new(),
                    tags: Vec::new(),
                    external_docs: None,
                    bindings: None,
                }),
            );
        }

        operation_map.insert(
            item.operation_id.to_owned(),
            Either::Right(Operation {
                action: item.kind.action(),
                channel: ReferenceObject::new_channel(&channel_key),
                title: None,
                summary: item.summary.map(str::to_owned),
                description: item.description.map(str::to_owned),
                security: Vec::new(),
                tags: Vec::new(),
                external_docs: None,
                bindings: None,
                traits: Vec::new(),
                messages: Some(vec![message_ref]),
                reply: None,
            }),
        );
    }

    asyncapiv3::spec::AsyncApiSpec::V3_0_0(asyncapiv3::spec::AsyncApiV3Spec {
        id: None,
        info: Info {
            title: title.to_owned(),
            version: version.to_owned(),
            description: description.map(str::to_owned),
            terms_of_service: None,
            contact: None,
            license: None,
            tags: Vec::new(),
            external_docs: None,
        },
        servers: server_map,
        default_content_type: Some("application/json".to_owned()),
        channels: channel_map,
        operations: operation_map,
        components: Components::default(),
    })
}

pub fn channel_item(
    address: &'static str,
    operation_id: &'static str,
    kind: OperationKind,
    message: Message,
    message_name: &'static str,
    summary: Option<&'static str>,
    description: Option<&'static str>,
) -> ChannelItem {
    ChannelItem {
        address,
        operation_id,
        kind,
        message,
        message_name,
        summary,
        description,
    }
}

fn merge_channel(existing: &mut RefOr<Channel>, message_key: &str, message: Message) {
    if let Either::Right(channel) = existing {
        channel
            .messages
            .entry(message_key.to_owned())
            .or_insert(Either::Right(message));
    }
}

pub fn object_schema(fields: Vec<(&'static str, schemars::Schema, bool)>) -> schemars::Schema {
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();

    for (name, schema, is_required) in fields {
        properties.insert(name.to_owned(), serde_json::to_value(schema).unwrap());
        if is_required {
            required.push(serde_json::Value::String(name.to_owned()));
        }
    }

    let mut object = serde_json::Map::new();
    object.insert(
        "type".to_owned(),
        serde_json::Value::String("object".to_owned()),
    );
    object.insert(
        "properties".to_owned(),
        serde_json::Value::Object(properties),
    );
    if !required.is_empty() {
        object.insert("required".to_owned(), serde_json::Value::Array(required));
    }

    schema_from_value(serde_json::Value::Object(object))
}

pub fn string_schema() -> schemars::Schema {
    schema_from_value(serde_json::json!({ "type": "string" }))
}

pub fn integer_schema(format: Option<&str>) -> schemars::Schema {
    let mut value = serde_json::json!({ "type": "integer" });
    if let Some(format) = format {
        value["format"] = serde_json::Value::String(format.to_owned());
    }
    schema_from_value(value)
}

pub fn number_schema() -> schemars::Schema {
    schema_from_value(serde_json::json!({ "type": "number" }))
}

pub fn boolean_schema() -> schemars::Schema {
    schema_from_value(serde_json::json!({ "type": "boolean" }))
}

pub fn array_schema(item: schemars::Schema) -> schemars::Schema {
    schema_from_value(serde_json::json!({
        "type": "array",
        "items": item,
    }))
}

impl ToSchema for String {
    fn schema() -> schemars::Schema {
        string_schema()
    }
}

impl ToSchema for str {
    fn schema() -> schemars::Schema {
        string_schema()
    }
}

impl ToSchema for bool {
    fn schema() -> schemars::Schema {
        boolean_schema()
    }
}

macro_rules! integer_schema_impl {
    ($ty:ty, $format:expr) => {
        impl ToSchema for $ty {
            fn schema() -> schemars::Schema {
                integer_schema($format)
            }
        }
    };
}

integer_schema_impl!(i8, None);
integer_schema_impl!(i16, None);
integer_schema_impl!(i32, Some("int32"));
integer_schema_impl!(i64, Some("int64"));
integer_schema_impl!(isize, Some("int64"));
integer_schema_impl!(u8, None);
integer_schema_impl!(u16, None);
integer_schema_impl!(u32, Some("int32"));
integer_schema_impl!(u64, Some("int64"));
integer_schema_impl!(usize, Some("int64"));

impl ToSchema for f32 {
    fn schema() -> schemars::Schema {
        number_schema()
    }
}

impl ToSchema for f64 {
    fn schema() -> schemars::Schema {
        number_schema()
    }
}

impl<T> ToSchema for Option<T>
where
    T: ToSchema,
{
    fn schema() -> schemars::Schema {
        let mut value = serde_json::to_value(T::schema()).unwrap();
        value["nullable"] = serde_json::Value::Bool(true);
        schema_from_value(value)
    }

    fn required() -> bool {
        false
    }
}

impl<T> ToSchema for Vec<T>
where
    T: ToSchema,
{
    fn schema() -> schemars::Schema {
        array_schema(T::schema())
    }
}

fn schema_from_value(value: serde_json::Value) -> schemars::Schema {
    serde_json::from_value(value).expect("asyncapify generated an invalid JSON schema")
}

fn short_type_name<T>() -> &'static str {
    std::any::type_name::<T>()
        .rsplit("::")
        .next()
        .unwrap_or("Message")
}

fn channel_key(address: &str) -> String {
    let key = address
        .trim_matches('/')
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_owned();

    if key.is_empty() {
        "channel".to_owned()
    } else {
        key
    }
}

fn message_key(name: &str) -> String {
    name.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' })
        .collect()
}
