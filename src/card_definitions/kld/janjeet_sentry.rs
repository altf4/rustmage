pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(2),
        },
    ])],
    activated: &[ActivatedAbility {
        targets: one(TargetRule::permanent(
            ARTIFACT_KIND | CREATURE_KIND,
            TargetRelation::Any,
        )),
        ..ActivatedAbility::tap(&[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: PlayerCounterKind::Energy,
                amount: 2,
            }),
            Instruction::may(1),
            Instruction::TapOrUntap,
        ])
    }],
    ..CardRules::EMPTY
};
