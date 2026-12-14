pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 3,
            ..ManaCost::ZERO
        }),
        kicked_entry_counters: 3,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::ControlledCreatureCounterPlaced(CounterKind::PlusOne),
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceInZone {
                zone: TargetZone::Graveyard,
                skip: 1,
            },
            Instruction::PutSourceOnLibraryTop {
                origin: TargetZone::Graveyard,
            },
        ],
    }],
    ..CardRules::EMPTY
};
