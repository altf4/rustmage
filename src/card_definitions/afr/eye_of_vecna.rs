pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1), Instruction::lose_life(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: generic(2),
                    skip: 2,
                },
                Instruction::draw(1),
                Instruction::lose_life(2),
            ],
        },
    ],
    ..CardRules::EMPTY
};
