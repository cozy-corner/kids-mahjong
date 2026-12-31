use mahjong_core::Shoupai;
use mahjong_core::ShoupaiView;

fn roundtrip(s: &str) {
    assert_eq!(Shoupai::from_notation(s).unwrap().to_notation(), s, "{s}");
}

#[test]
fn plain_shoupai_roundtrips() {
    roundtrip("m123p456s789z1122");
}

#[test]
fn shoupai_with_fulou_roundtrips() {
    roundtrip("m123p456s789z11,m555=");
}

#[test]
fn fulou_variants_roundtrip() {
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
