pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::scry(3)],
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
                Instruction::draw(3),
            ],
        },
    ],
    ..CardRules::EMPTY
};
