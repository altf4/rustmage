pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControllerLifeAboveStarting { minimum: 1 }),
                minimum: 1,
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
