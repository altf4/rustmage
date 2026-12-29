pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::CANT_BLOCK,
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::InterveningIf {
                    guard: StepGuard::SourceInYourGraveyard,
                    event: &TriggerCondition::LANDFALL,
                },
            },
        },
        &[Instruction::GrantSourceGraveyardCast],
    )],
    ..CardRules::EMPTY
};
