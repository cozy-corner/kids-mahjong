use mahjong_core::{Ankan, Chi, Daiminkan, Kakan, Meld, Peng};

macro_rules! meld_of {
    ($name:ident, $variant:ident) => {
        pub fn $name(s: &str) -> $variant {
            match Meld::parse(s) {
                Ok(Meld::$variant(meld)) => meld,
                other => panic!("{s} is not a {}: {other:?}", stringify!($name)),
            }
        }
    };
}

meld_of!(chi, Chi);
meld_of!(peng, Peng);
meld_of!(daiminkan, Daiminkan);
meld_of!(kakan, Kakan);
meld_of!(ankan, Ankan);
