pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red; 2])),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    ..CardRules::EMPTY
};
