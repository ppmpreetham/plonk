pub trait Named: Copy + PartialEq + 'static {
    const ALL: &'static [Self];

    fn name(self) -> &'static str;
    fn title(self) -> &'static str;
    fn note(self) -> &'static str;
}

#[macro_export]
macro_rules! named {
    ($vis:vis enum $name:ident {
        $first:ident = $key:literal, $title:literal, $note:literal;
        $($item:ident = $item_key:literal, $item_title:literal, $item_note:literal;)*
    }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        $vis enum $name {
            #[default]
            $first,
            $($item,)*
        }

        impl $name {
            pub const ALL: &'static [Self] = &[Self::$first, $(Self::$item),*];

            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    Self::$first => $key,
                    $(Self::$item => $item_key,)*
                }
            }

            #[must_use]
            pub const fn title(self) -> &'static str {
                match self {
                    Self::$first => $title,
                    $(Self::$item => $item_title,)*
                }
            }

            #[must_use]
            pub const fn note(self) -> &'static str {
                match self {
                    Self::$first => $note,
                    $(Self::$item => $item_note,)*
                }
            }

            #[must_use]
            pub fn next(self) -> Self {
                Self::ALL[(self as usize + 1) % Self::ALL.len()]
            }
        }

        impl $crate::Named for $name {
            const ALL: &'static [Self] = Self::ALL;

            fn name(self) -> &'static str {
                self.name()
            }

            fn title(self) -> &'static str {
                self.title()
            }

            fn note(self) -> &'static str {
                self.note()
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = $crate::Fault;

            fn from_str(name: &str) -> Result<Self, $crate::Fault> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|item| item.name().eq_ignore_ascii_case(name))
                    .ok_or($crate::Fault::Unknown(concat!($key, $(", ", $item_key),*)))
            }
        }
    };
}
