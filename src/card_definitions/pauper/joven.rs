pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::Red; 3])),
        one(TargetRule::Filtered {
            base: &TargetRule::ARTIFACT,
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
