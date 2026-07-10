//! Internal macros: forward-compatible string enums and pagination-trait wiring.

/// Define a forward-compatible string enum (the AWS-SDK pattern).
///
/// Expands to a `#[non_exhaustive]` enum with the given variants plus an
/// `Unknown(String)` catch-all that preserves the raw wire value losslessly.
/// The Telnyx spec is auto-synced multiple times per day, so new enum values
/// WILL appear; deployed binaries must keep working when they do.
///
/// Generated impls: `as_str`, `Display`, `From<&str>`, `From<String>`,
/// `Serialize` (as the wire string) and `Deserialize` (unknown values map to
/// `Unknown`). serde's `#[serde(other)]` cannot capture the value, hence this
/// macro instead of a derive.
#[allow(unused_macros)] // used by resource modules as product phases land
macro_rules! open_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $Name:ident {
            $( $(#[$vmeta:meta])* $Variant:ident => $wire:literal ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        $vis enum $Name {
            $( $(#[$vmeta])* $Variant, )+
            /// A value this SDK version does not know about; the raw wire
            /// string is preserved. Match on [`Self::as_str`] rather than on
            /// this variant — today's `Unknown("x")` becomes a real variant in
            /// a later release.
            Unknown(String),
        }

        impl $Name {
            /// The wire representation of this value.
            $vis fn as_str(&self) -> &str {
                match self {
                    $( Self::$Variant => $wire, )+
                    Self::Unknown(s) => s.as_str(),
                }
            }
        }

        impl ::core::fmt::Display for $Name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl ::core::convert::From<&str> for $Name {
            fn from(s: &str) -> Self {
                match s {
                    $( $wire => Self::$Variant, )+
                    other => Self::Unknown(other.to_owned()),
                }
            }
        }

        impl ::core::convert::From<::std::string::String> for $Name {
            fn from(s: ::std::string::String) -> Self {
                Self::from(s.as_str())
            }
        }

        impl ::serde::Serialize for $Name {
            fn serialize<S: ::serde::Serializer>(&self, s: S) -> ::core::result::Result<S::Ok, S::Error> {
                s.serialize_str(self.as_str())
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $Name {
            fn deserialize<D: ::serde::Deserializer<'de>>(d: D) -> ::core::result::Result<Self, D::Error> {
                let s = <::std::string::String as ::serde::Deserialize>::deserialize(d)?;
                Ok(Self::from(s.as_str()))
            }
        }
    };
}

/// Wire a mode-A (numbered) list-params struct into [`crate::pagination::PageParams`].
/// The struct must have `page_number: Option<u32>` and `page_size: Option<u32>` fields.
#[allow(unused_macros)] // used by resource modules as product phases land
macro_rules! impl_page_params {
    ($ty:ty) => {
        impl $crate::pagination::PageParams for $ty {
            fn page_number(&self) -> Option<u32> {
                self.page_number
            }
            fn set_page_number(&mut self, n: u32) {
                self.page_number = Some(n);
            }
        }
    };
}

/// Wire a mode-B (cursor) list-params struct into [`crate::pagination::CursorParams`].
/// The struct must have a `page_after: Option<String>` field.
#[allow(unused_macros)]
macro_rules! impl_cursor_params {
    ($ty:ty) => {
        impl $crate::pagination::CursorParams for $ty {
            fn page_after(&self) -> Option<&str> {
                self.page_after.as_deref()
            }
            fn set_page_after(&mut self, cursor: Option<String>) {
                self.page_after = cursor;
            }
        }
    };
}

/// Wire a Call Control command-params struct into
/// [`crate::calls::CallCommandParams`]. The struct must have a
/// `command_id: Option<String>` field.
#[cfg(feature = "calls")]
macro_rules! impl_call_command {
    ($ty:ty) => {
        impl $crate::calls::CallCommandParams for $ty {
            fn command_id(&self) -> Option<&str> {
                self.command_id.as_deref()
            }
            fn set_command_id(&mut self, id: String) {
                self.command_id = Some(id);
            }
        }
    };
}

#[cfg(feature = "calls")]
pub(crate) use impl_call_command;
#[allow(unused_imports)]
pub(crate) use impl_cursor_params;
pub(crate) use impl_page_params;
pub(crate) use open_enum;

#[cfg(test)]
mod tests {
    open_enum! {
        /// Test enum.
        pub(crate) enum Fruit {
            /// Apple.
            Apple => "apple",
            Banana => "banana",
        }
    }

    #[test]
    fn round_trips_known_and_unknown() {
        assert_eq!(Fruit::from("apple"), Fruit::Apple);
        assert_eq!(Fruit::Apple.as_str(), "apple");
        assert_eq!(Fruit::Apple.to_string(), "apple");

        let unknown = Fruit::from("dragonfruit");
        assert_eq!(unknown, Fruit::Unknown("dragonfruit".into()));
        assert_eq!(unknown.as_str(), "dragonfruit");

        let json = serde_json::to_string(&unknown).unwrap();
        assert_eq!(json, "\"dragonfruit\"");
        let back: Fruit = serde_json::from_str(&json).unwrap();
        assert_eq!(back, unknown);

        let known: Fruit = serde_json::from_str("\"banana\"").unwrap();
        assert_eq!(known, Fruit::Banana);
    }
}
