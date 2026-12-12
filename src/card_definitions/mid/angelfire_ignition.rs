pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE.union(
                    Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
                )),
            },
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 2,
            colored: [1, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
