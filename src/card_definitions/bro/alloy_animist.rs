pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(ARTIFACT_KIND),
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                artifact: true,
                base: Some((4, 4)),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
        )],
    )],
    ..CardRules::EMPTY
};
