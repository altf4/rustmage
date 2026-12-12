pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::HasCounters,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING.union(Keywords::LIFELINK),
            },
        ],
    ),
    ..CardRules::EMPTY
};
