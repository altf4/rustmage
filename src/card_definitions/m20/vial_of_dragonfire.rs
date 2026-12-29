const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::damage(2)],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
