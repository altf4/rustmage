pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(1 | 16)),
        &[Instruction::CreateHastyCopiesWithDelayedSacrifice(
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
