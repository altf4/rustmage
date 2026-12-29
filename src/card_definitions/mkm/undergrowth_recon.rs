pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::in_your_graveyard(2)),
        program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
    }],
    ..CardRules::EMPTY
};
