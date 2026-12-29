pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(
            ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::PlusOne, 1),
        )],
    ),
    extras: &CardExtras {
        mayhem_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
