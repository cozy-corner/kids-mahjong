use mahjong_core::{Angang, Chi, Daminggang, Fulou, Kakan, Peng};

macro_rules! fulou_of {
    ($name:ident, $variant:ident) => {
        pub fn $name(s: &str) -> $variant {
            match Fulou::parse(s) {
                Ok(Fulou::$variant(fulou)) => fulou,
                other => panic!("{s} is not a {}: {other:?}", stringify!($name)),
            }
        }
    };
}

fulou_of!(chi, Chi);
fulou_of!(peng, Peng);
fulou_of!(daminggang, Daminggang);
fulou_of!(kakan, Kakan);
fulou_of!(angang, Angang);
