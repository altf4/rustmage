pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red])),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    ..CardRules::EMPTY
};
