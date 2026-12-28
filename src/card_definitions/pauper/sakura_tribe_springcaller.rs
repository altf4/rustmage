pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddRetainedManaScaled {
            color: 4,
            amount: AmountValue::Fixed(1),
            retention: ManaRetention::Turn,
        }],
    }],
    ..CardRules::EMPTY
};
