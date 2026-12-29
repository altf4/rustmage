pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::up_to(1, TargetRule::your_permanent(1 | 16)),
        program: &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    }],

    ..CardRules::EMPTY
};
