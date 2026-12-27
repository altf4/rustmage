pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledMulticoloredCreatureBonus {
            other: true,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::OtherControlledMulticoloredCreatureDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedGraveyardObjectsToHand],
        },
    ],
    ..CardRules::EMPTY
};
