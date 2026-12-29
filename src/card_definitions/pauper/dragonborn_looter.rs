pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    ..CardRules::EMPTY
};
