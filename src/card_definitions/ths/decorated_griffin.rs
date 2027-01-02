pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        &[Instruction::PreventNextCombatDamageToController(
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
