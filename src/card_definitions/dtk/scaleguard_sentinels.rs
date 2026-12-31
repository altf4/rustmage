pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        cast_controlled_subtype: Some("Dragon"),
        reveal_hand_subtype_or_pay: Some(RevealHandSubtypeCost {
            subtype: "Dragon",
            fallback_generic: 0,
        }),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfCastWithRevealedOrControlledSubtype(1),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
