pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::FirstCombatPhase,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::You,
            },
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};
