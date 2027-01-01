pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Green])),
        &[Instruction::Monstrosity(AmountValue::Fixed(4))],
    )],
    ..CardRules::EMPTY
};
