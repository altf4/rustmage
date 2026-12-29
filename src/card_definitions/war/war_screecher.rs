pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::White]))
        },
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            1,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
