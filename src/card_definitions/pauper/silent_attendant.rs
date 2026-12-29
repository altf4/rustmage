const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost::TAP,
        program: &[Instruction::gain_life(1)],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
