pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[
            Instruction::damage(2),
            Instruction::RemoveKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            },
        ],
    )],
    ..CardRules::EMPTY
};
