pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::BLACK)
        },
        &[Instruction::LoseLife(
            PlayerSet::Each,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};
