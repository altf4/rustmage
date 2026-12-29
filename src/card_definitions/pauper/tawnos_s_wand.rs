pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtMost(2),
        }),
        &[Instruction::cannot_be_blocked(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
