const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(1)],
        ..ACTIVATION
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(5)],
    }],
    ..CardRules::EMPTY
};
