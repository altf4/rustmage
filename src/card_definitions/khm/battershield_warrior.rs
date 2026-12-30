pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};
