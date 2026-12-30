pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::Fixed([
            0, 1, 0, 1, 0, 0,
        ]))],
    )],
    ..CardRules::EMPTY
};
