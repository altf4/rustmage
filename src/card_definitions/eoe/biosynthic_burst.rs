// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::REACH
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::INDESTRUCTIBLE),
            },
            Instruction::Untap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
