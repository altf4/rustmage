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
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                multicolored: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ReturnDelayedGraveyardObjectsToHand],
        ),
    ],
    ..CardRules::EMPTY
};
