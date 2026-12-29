const X: CardExtras = CardExtras {
    x_symbols: 1,
    ..CardExtras::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::TargetsExactlyX,
            Instruction::DamageDivided {
                total: AmountValue::Fixed(8),
                remember_creatures: false,
            },
        ],
    ),
    extras: &X,
    ..CardRules::EMPTY
};
