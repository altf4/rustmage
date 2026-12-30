pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    ),
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(3, &[ChoiceColor::Black]), 3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
