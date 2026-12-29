pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::Object(ObjectTarget {
                kinds: 32,
                other: true,
                ..ObjectTarget::YOURS
            }),
        ),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
