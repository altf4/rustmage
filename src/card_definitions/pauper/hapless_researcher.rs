pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    ..CardRules::EMPTY
};
