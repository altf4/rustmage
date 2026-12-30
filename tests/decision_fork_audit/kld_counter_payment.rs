use super::*;

const PAYMENT: CardRules = spell(&[
    Instruction::PutPlayerCountersScaled {
        players: PlayerSet::Controller,
        kind: PlayerCounterKind::Energy,
        amount: AmountValue::Fixed(80),
    },
    Instruction::MayPayVariablePlayerCounters {
        kind: PlayerCounterKind::Energy,
        skip: 1,
    },
    Instruction::GainLife(PlayerSet::Controller, AmountValue::PaidPlayerCounters),
]);

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Opt"]).rules("Opt", &PAYMENT).start(audit);
    trial.resolve("Opt");
    assert_eq!(trial.kind(), K::PlayerCounterAmount);
    let own = trial.game().observe(P0).player_counter_choice.unwrap();
    assert_eq!(own.kind, PlayerCounterKind::Energy);
    assert_eq!(own.maximum, 80);
    assert!(trial.game().observe(P1).player_counter_choice.is_none());
    let payment = |amount| Action::ChoosePlayerCounterAmount { amount };
    trial.reject(payment(81));
    trial.raw(payment(2), payment(81));
    trial.act(payment(40));
    assert_eq!(trial.game().observe(P0).players[P0.index()].life, 60);
}
