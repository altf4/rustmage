pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            },
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16533)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
