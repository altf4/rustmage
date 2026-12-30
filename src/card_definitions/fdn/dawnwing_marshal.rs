pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White])),
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            1,
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
