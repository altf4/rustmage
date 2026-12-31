pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        &[Instruction::Bolster(AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};
