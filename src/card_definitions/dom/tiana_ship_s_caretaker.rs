// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::You,
                subject: DepartureSubject::AuraOrEquipment,
                ..DepartureRule::DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may(1),
                Instruction::ReturnDelayedGraveyardObjectsToHand,
            ],
        },
    ],
    ..CardRules::EMPTY
};
