pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Opponent,
            guard: StepGuard::Expression {
                value: StatValue::OpponentHandSize,
                minimum: None,
                maximum: Some(2),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    }],
    ..CardRules::EMPTY
};
