pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard(
            PlayerSet::Opponent,
            AmountValue::Fixed(2),
        )],
    ),
    extras: &CardExtras {
        has_delve: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
