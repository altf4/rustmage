pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::REACH
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::HEXPROOF)
                    .union(Keywords::INDESTRUCTIBLE),
            },
        ],
    ),
    ..CardRules::EMPTY
};
