const PREVENT: &[Instruction] = &[Instruction::PreventControlledCreatureDamageThisTurn];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: PREVENT,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: PREVENT,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                BattlefieldGroupEffect::Tap,
            )],
        },
    ],
    ..CardRules::EMPTY
};
