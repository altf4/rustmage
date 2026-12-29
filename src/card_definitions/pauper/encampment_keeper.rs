pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FIRST_STRIKE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(7, &[ChoiceColor::White]))
        },
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            2,
            2,
        )],
    )],
    ..CardRules::EMPTY
};
