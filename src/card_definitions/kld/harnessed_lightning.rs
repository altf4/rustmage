pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(3),
            },
            Instruction::MayPayVariablePlayerCounters {
                kind: PlayerCounterKind::Energy,
                skip: 1,
            },
            Instruction::damage_amount(AmountValue::PaidPlayerCounters),
        ],
    ),
    ..CardRules::EMPTY
};
