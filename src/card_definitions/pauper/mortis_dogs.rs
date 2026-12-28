pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, 2, 0)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::SourceLastKnownPower,
            )],
        },
    ],
    ..CardRules::EMPTY
};
