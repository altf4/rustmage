pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(2),
            },
            Instruction::MayPayVariablePlayerCounters {
                kind: PlayerCounterKind::Energy,
                skip: 1,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::PaidPlayerCounters,
                power: -1,
                toughness: -1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
