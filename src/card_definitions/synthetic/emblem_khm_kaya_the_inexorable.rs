pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CastOwnedHandGraveyardExileFree(
            CastFilter::Legendary,
        )],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
