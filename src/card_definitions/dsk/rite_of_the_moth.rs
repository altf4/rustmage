// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
        )],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            3,
            &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Black],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
