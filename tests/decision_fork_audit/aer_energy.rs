use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    let mut t = Deal::new(&["Opt"])
        .rules(
            "Opt",
            &spell(&[
                Instruction::PutPlayerCountersScaled {
                    players: PlayerSet::Controller,
                    kind: PlayerCounterKind::Energy,
                    amount: AmountValue::Fixed(2),
                },
                Instruction::MayPayPlayerCounters {
                    cost: PlayerCounterCost {
                        kind: PlayerCounterKind::Energy,
                        amount: 2,
                    },
                    skip: 1,
                },
                Instruction::GainLife(PlayerSet::Controller, 3),
            ]),
        )
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectOptional);
    let controller = t.game().observe(P0);
    let opponent = t.game().observe(P1);
    assert_eq!(
        controller.players[P0.index()].other_counters,
        opponent.players[P0.index()].other_counters
    );
    t.act(Action::ChooseOptional { accept: true });
}
