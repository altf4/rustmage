pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueAtMost {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            amount: AmountValue::ChosenX,
            maximum: None,
        }),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
