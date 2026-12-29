pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
        },
        one(TargetRule::Union(&[
            TargetRule::PLAYER,
            TargetRule::PLANESWALKER,
        ])),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};
