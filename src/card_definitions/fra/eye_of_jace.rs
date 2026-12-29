// Direct Oracle and pinned XMage behavior; gated pending integration tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::surveil(1),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GRAVEYARD_CARDS,
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 3,
            },
            Instruction::SacrificeSource,
            Instruction::damage_players(PlayerSet::Opponent, 2),
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
