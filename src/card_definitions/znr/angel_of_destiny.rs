pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 6),
    keywords: Keywords::FLYING.union(Keywords::DOUBLE_STRIKE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLifeForDamageEventPlayers],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::ControllerLifeAboveStarting { minimum: 15 },
                    minimum: Some(1),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseGame(PlayerSet::PlayersAttackedBySource)],
        },
    ],
    ..CardRules::EMPTY
};
