// Direct typed obligations reviewed against complete Oracle and pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
            },
        ],
    ),
    ..CardRules::EMPTY
};
