pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            &[Instruction::create_tokens(Card::from_catalogue_id(9295), 1)],
        )
    }],
    ..CardRules::EMPTY
};
