pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5296), 1)],
    )],
    ..CardRules::EMPTY
};
