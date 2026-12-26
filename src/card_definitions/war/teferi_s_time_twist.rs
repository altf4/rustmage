pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ExileTargetsRemember,
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ReturnDelayedExiledPermanentsToOwnersWithTypeCounters(&[
                TypeEntryCounter {
                    kinds: 1,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
            ]),
        ],
    }],
    ..CardRules::EMPTY
};
