pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
        },
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES_WITHOUT_FLYING,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
