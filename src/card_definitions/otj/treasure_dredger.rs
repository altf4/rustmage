pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            life: 1,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::create_tokens(Card(5302), 1)],
    )],
    ..CardRules::EMPTY
};
