// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
                Instruction::RegisterEarthbendReturn,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CounterPlacedByYou {
                kind: CounterKind::PlusOne,
                filter: CountFilter::battlefield(CastRelation::Any, CREATURE_KIND),
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayOncePerTurn { skip: 2 },
                Instruction::RecordOncePerTurn,
                Instruction::GainLife(PlayerSet::Controller, AmountValue::CounterPlacementAmount),
            ],
        },
    ],
    ..CardRules::EMPTY
};
