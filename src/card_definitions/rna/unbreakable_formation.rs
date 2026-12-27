pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantCreaturesRemembering {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::IfCastDuringYourMainPhase { skip: 2 },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::GrantRememberedCreatures(Keywords::VIGILANCE),
        ],
    ),
    ..CardRules::EMPTY
};
