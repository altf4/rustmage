use super::*;

const PAYMENT: CardRules = spell(&[
    Instruction::PutPlayerCountersScaled {
        players: PlayerSet::Controller,
        kind: PlayerCounterKind::Energy,
        amount: AmountValue::Fixed(4),
    },
    Instruction::MayPayPlayerCounters {
        cost: PlayerCounterCost {
            kind: PlayerCounterKind::Energy,
            amount: 2,
        },
        skip: 1,
    },
    Instruction::gain_life(2),
]);

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Opt"]).rules("Opt", &PAYMENT).start(audit);
    trial.resolve("Opt");
    assert_eq!(format!("{:?}", trial.kind()), "PlayerCounterAmount");
    let payment = |amount: u64| {
        serde_json::from_value(serde_json::json!({
            "kind": "ChoosePlayerCounterAmount",
            "amount": amount,
        }))
        .unwrap()
    };
    trial.reject(payment(5));
    trial.act(payment(2));
    assert_eq!(trial.game().observe(P0).players[P0.index()].life, 22);
}
