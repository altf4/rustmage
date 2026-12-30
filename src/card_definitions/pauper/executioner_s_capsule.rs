pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            .with_self_sacrifice(),
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(colors::BLACK),
        }),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
