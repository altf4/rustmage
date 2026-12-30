pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
