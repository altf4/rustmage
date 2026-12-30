// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SetPlayersLife {
            players: PlayerSet::Controller,
            value: ResolvedStatValue::Fixed(26),
        }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::SetPlayersLife {
            players: PlayerSet::Controller,
            value: ResolvedStatValue::Fixed(26),
        }],
    )],
    extras: &CardExtras {
        opening_hand_upkeep_trigger: Some(0),
        opening_hand_first_global_upkeep: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
