// Direct typed behavior; complete Oracle and pinned executable sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 2),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::INDESTRUCTIBLE).when(StatValue::AtLeast {
                value: &StatValue::SourceCounters(CounterKind::Divinity),
                minimum: 1,
            }),
        )],
    }],
    extras: &CardExtras {
        hand_cast_entry_counters: &[(CounterKind::Divinity, 1)],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Divinity), 1)),
            ..ActivationCost::ZERO
        },
        &[Instruction::discard_hand(PlayerSet::Opponent)],
    )],
    ..CardRules::EMPTY
};
