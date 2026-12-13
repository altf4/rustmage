pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::EndCombat,
            relation: CastRelation::You,
            guard: StepGuard::FirstCombatPhase,
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::Untap, Instruction::AdditionalCombat],
    }],
    ..CardRules::EMPTY
};
