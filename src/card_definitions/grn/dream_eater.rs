pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::surveil(4),
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
        },
    ],

    ..CardRules::EMPTY
};
