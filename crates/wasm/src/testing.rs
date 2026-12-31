use mahjong_core::{Ankan, Chi, Daiminkan, Kakan, Mianzi, Peng};

macro_rules! mianzi_of {
    ($name:ident, $variant:ident) => {
        pub fn $name(s: &str) -> $variant {
            match Mianzi::parse(s) {
                Ok(Mianzi::$variant(mianzi)) => mianzi,
                other => panic!("{s} is not a {}: {other:?}", stringify!($name)),
            }
        }
    };
}

mianzi_of!(chi, Chi);
mianzi_of!(peng, Peng);
mianzi_of!(daiminkan, Daiminkan);
mianzi_of!(kakan, Kakan);
mianzi_of!(ankan, Ankan);
