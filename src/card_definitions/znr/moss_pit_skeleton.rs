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
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::ControlledCreatureCounterPlaced(CounterKind::PlusOne),
        },
        &[
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Graveyard), 1),
            Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Graveyard,
                position: LibraryPosition::TOP,
            },
        ],
    )],
    ..CardRules::EMPTY
};
