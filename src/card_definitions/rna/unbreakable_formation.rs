pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantCreaturesRemembering {
                filter: CreatureFilter::YOURS,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::IfCastDuringYourMainPhase { skip: 2 },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantRememberedCreatures(Keywords::VIGILANCE),
        ],
    ),
    ..CardRules::EMPTY
};
