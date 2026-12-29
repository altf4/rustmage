// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::You,
                subject: DepartureSubject::AuraOrEquipment,
                ..DepartureRule::DIES
            }),
            &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[
                Instruction::may(1),
                Instruction::ReturnDelayedGraveyardObjectsToHand,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
