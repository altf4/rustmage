pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::Untap,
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
