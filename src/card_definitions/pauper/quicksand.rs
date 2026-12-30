pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::TAP.with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                },
                predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
            }),
            &[Instruction::grow(Subject::Targets, -1, -2)],
        ),
    ],
    ..CardRules::EMPTY
};
