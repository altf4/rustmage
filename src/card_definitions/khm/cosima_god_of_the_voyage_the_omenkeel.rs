pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
            Instruction::ExileSourceWithLandfallReturn(CounterKind::Voyage),
        ],
    }],
    ..CardRules::EMPTY
};
