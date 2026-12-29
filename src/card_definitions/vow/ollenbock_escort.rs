pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::HasCounter(CounterKind::PlusOne),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
        }],
    )],
    ..CardRules::EMPTY
};
