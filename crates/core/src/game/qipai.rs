use super::ju::{Fengpai, Ju};
use super::{Shared, Status};
use crate::choice::{Diyizimo, NGang, NengRong};
use crate::he::He;
use crate::message::{Message, QipaiAll};
use crate::seat::{Feng, Seats};
use crate::seating::Seating;
use crate::shoupai::{Shoupai, WaitingZimo};

pub(super) fn qipai(shared: &mut Shared) -> Status {
    let mut shan = shared.new_shan();
    let seating = Seating::new(shared.qijia, shared.round.jushu);
    let waiting: Seats<WaitingZimo> =
        Seats::from(Feng::ALL.map(|_| WaitingZimo::new(std::array::from_fn(|_| shan.zimo()))));
    let defen = Seats::from(Feng::ALL.map(|feng| shared.defen[seating.player_id(feng)]));
    let all = QipaiAll {
        round: shared.round,
        defen,
        baopai: shan.baopai()[0],
        shoupai: waiting.clone(),
    };
    let ju = Ju {
        seating,
        shan,
        shoupai: Seats::from(Feng::ALL.map(|feng| Shoupai::from(waiting[feng].clone()))),
        he: Seats::from_fn(He::new),
        diyizimo: Diyizimo::Yes,
        fengpai: if shared.rule.abortive_draws {
            Fengpai::Possible
        } else {
            Fengpai::No
        },
        gang: false,
        lizhi: Seats::from([None; 4]),
        yifa: Seats::from([false; 4]),
        n_gang: NGang::ZERO,
        neng_rong: Seats::from([NengRong::Yes; 4]),
        changbang: shared.round.jicun.changbang,
    };
    let messages = ju.to_each(|feng| Message::Qipai(all.view_for(feng)));
    let status = Status::Qipai(ju);
    shared.call_players(&status, messages);
    status
}
