// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::SetCreatureForm {
            types: &["Fractal"],
            colors: colors::BLUE | colors::GREEN,
            base: AmountValue::Sum(&[AmountValue::ChosenX, AmountValue::Fixed(1)]),
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
