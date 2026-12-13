pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::CreaturesDiedThisTurn),
                    minimum: 3,
                    skip: 1,
                },
                Instruction::Draw(PlayerSet::Controller, 3),
            ],
        },
    ],
    ..CardRules::EMPTY
};
