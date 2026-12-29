pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::your_permanent(1 | PLANESWALKER_KIND),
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
                    kinds: 1,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                TypeEntryCounter {
                    kinds: 64,
                    kind: CounterKind::Loyalty,
                    amount: 1,
                },
            ]),
        ],
    }],
    ..CardRules::EMPTY
};
