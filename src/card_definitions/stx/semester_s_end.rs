pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::your_permanent(CREATURE_KIND | PLANESWALKER_KIND),
        ),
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
                TypeEntryCounter {
                    kinds: PLANESWALKER_KIND,
                    kind: CounterKind::Loyalty,
                    amount: 1,
                },
            ]),
        ],
    }],
    ..CardRules::EMPTY
};
