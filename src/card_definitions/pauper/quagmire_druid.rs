pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        },
        one(TargetRule::ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
