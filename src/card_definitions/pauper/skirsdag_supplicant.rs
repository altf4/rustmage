pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
        },
        &[Instruction::LoseLife(
            PlayerSet::Each,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};
