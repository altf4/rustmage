pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(
            Card::from_catalogue_id(11424),
            1,
        )],
    }],
    ..CardRules::EMPTY
};
