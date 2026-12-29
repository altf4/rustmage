pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::LAND,
            predicate: &TargetPredicate::Snow,
        }),
        &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                base: Some((2, 2)),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
        )],
    )],
    ..CardRules::EMPTY
};
