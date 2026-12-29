pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE.union(
                    Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
                )),
            },
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
