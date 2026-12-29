pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[
            Instruction::draw(1),
            Instruction::discard(1),
            Instruction::create_tokens(Card(5302), 1),
        ],
    )],
    ..CardRules::EMPTY
};
