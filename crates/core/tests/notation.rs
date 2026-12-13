use mahjong_core::{Hand, Honor, Meld, ParseError, Tile, TileKind};

fn roundtrip(s: &str) {
    assert_eq!(Hand::from_notation(s).unwrap().to_notation(), s, "{s}");
}

#[test]
fn plain_hand_roundtrips() {
    roundtrip("m123p456s789z1122");
}

#[test]
fn hand_with_meld_roundtrips() {
    roundtrip("m123p456s789z11,m555=");
}

#[test]
fn meld_variants_roundtrip() {
    for s in [
        "m123p456s789z1,m1-23",
        "m123p456s789z1,m12-3",
        "m123p456s789z1,m123-",
        "m123p456z1,p555+,s777-",
        "m123p456z2,z111=1",
        "m123p456z2,z1111-",
        "m123p456z2,z1111",
        "m123p456z1,m550=",
        "m123p456z1,m5550+",
        "m123p456z1,m555=0",
        "m123p456s789z11,m555=,",
    ] {
        roundtrip(s);
    }
}

#[test]
fn riichi_flag() {
    let h = Hand::from_notation("m123p456s789z1122*").unwrap();
    assert!(h.is_riichi());
    assert_eq!(h.to_notation(), "m123p456s789z1122*");
    assert!(
        !Hand::from_notation("m123p456s789z1122")
            .unwrap()
            .is_riichi()
    );
}

#[test]
fn red_tiles_are_preserved() {
    roundtrip("m055");
    roundtrip("m123p0s789z1122");
    roundtrip("m1234p1234s1234z1m0");
}

#[test]
fn drawn_tile_is_kept_apart() {
    let h = Hand::from_notation("m1234p1234s123z11m5").unwrap();
    assert_eq!(h.to_notation(), "m1234p1234s123z11m5");
}

#[test]
fn tile_construction_rules() {
    assert_eq!(
        Tile::new(TileKind::Honor(Honor::East), true),
        Err(ParseError::InvalidTile)
    );
    assert_eq!(Tile::parse("z0"), Err(ParseError::InvalidTile));
    let three = Tile::parse("m3").unwrap();
    assert_eq!(Tile::new(three.kind(), true), Err(ParseError::InvalidTile));
    let red = Tile::parse("p0").unwrap();
    assert!(red.is_red());
    assert_eq!(red.to_string(), "p0");
    assert_eq!(Tile::parse("z7").unwrap().to_string(), "z7");
    assert_eq!(Tile::parse("s5").unwrap().to_string(), "s5");
    assert_eq!(Tile::parse("m55"), Err(ParseError::InvalidTile));
}

#[test]
fn invalid_hands() {
    assert_eq!(Hand::from_notation("z8"), Err(ParseError::InvalidTile));
    assert_eq!(Hand::from_notation("z0"), Err(ParseError::InvalidTile));
    assert_eq!(Hand::from_notation("m1a"), Err(ParseError::InvalidTile));
    assert_eq!(Hand::from_notation("123"), Err(ParseError::InvalidTile));
    assert_eq!(Hand::from_notation("m11111"), Err(ParseError::TooMany));
    assert_eq!(Hand::from_notation("m1111,m111+"), Err(ParseError::TooMany));
    assert_eq!(
        Hand::from_notation("m123p456s789z1122m12"),
        Err(ParseError::TooMany)
    );
}

#[test]
fn invalid_melds() {
    for s in [
        "m123,m135-",
        "m123,m1-2",
        "m123,z1-23",
        "m123,m123+",
        "m123,m555",
        "m123,m5=",
        "m123,z888=",
        "m123,,m555=",
        "m123,",
    ] {
        assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidMeld), "{s}");
    }
}

#[test]
fn meld_parse_display() {
    let m = Meld::parse("m31-2").unwrap();
    assert_eq!(m.to_string(), "m1-23");
    assert!(Meld::parse("m555").is_err());
}

#[test]
fn riichi_requires_closed_hand() {
    for s in [
        "m123p456s78z11*,m555=",
        "m123p456s78z11*,m1-23",
        "m123p456s78z11*,m5555+",
        "m123p456s78z11*,m555=5",
    ] {
        assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidMeld), "{s}");
    }
    assert!(
        Hand::from_notation("m123p456s78z11*,m5555")
            .unwrap()
            .is_riichi()
    );
}

#[test]
fn chi_own_tiles_are_normalized() {
    assert_eq!(Meld::parse("m1-32"), Meld::parse("m1-23"));
    let a = Hand::from_notation("m123,m1-32").unwrap();
    let b = Hand::from_notation(&a.to_notation()).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.to_notation(), "m123,m1-23");
}

#[test]
fn pon_notation_does_not_mark_the_called_tile() {
    let a = Meld::parse("m055=").unwrap();
    assert_eq!(a, Meld::parse("m505=").unwrap());
    assert_eq!(a, Meld::parse("m550=").unwrap());
    assert_eq!(a.to_string(), "m550=");
}

#[test]
fn daiminkan_and_kakan_keep_the_red_tile_position() {
    assert_ne!(Meld::parse("m5550+"), Meld::parse("m5505+"));
    assert_ne!(Meld::parse("m555=0"), Meld::parse("m555=5"));
    assert_eq!(Meld::parse("m5505+").unwrap().to_string(), "m5505+");
}

#[test]
fn leftover_characters_are_rejected() {
    for s in ["m123x", "m123*x", "m123 ", "m123p"] {
        assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidTile), "{s}");
    }
    for s in ["m123,m555=x", "m123,m1-23x", "m123,m5555+x", "m123,m555=5x"] {
        assert_eq!(Hand::from_notation(s), Err(ParseError::InvalidMeld), "{s}");
    }
}
