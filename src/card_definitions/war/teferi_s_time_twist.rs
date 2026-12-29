pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(0)),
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
                    kinds: CREATURE_KIND,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
            ]),
        ],
    }],
    ..CardRules::EMPTY
};
