pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Green])),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    ..CardRules::EMPTY
};
