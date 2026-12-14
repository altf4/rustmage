pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::CANT_BLOCK,
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 2,
        }),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::YourTurn,
                event: &TriggerCondition::InterveningIf {
                    guard: StepGuard::SourceInYourGraveyard,
                    event: &TriggerCondition::LandEntersYou,
                },
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantSourceGraveyardCast],
    }],
    ..CardRules::EMPTY
};
