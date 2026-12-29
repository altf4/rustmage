pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::REACH,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            .with_self_sacrifice(),
        &[Instruction::Proliferate(AmountValue::Fixed(1))],
    )],
    ..CardRules::EMPTY
};
