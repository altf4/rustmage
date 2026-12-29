pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ReturnDelayedGraveyardObjectsToHand],
        ),
    ],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingCreatureDeathPlain),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
