// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
        )],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [2, 0, 1, 0, 0, 0],
            generic: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
