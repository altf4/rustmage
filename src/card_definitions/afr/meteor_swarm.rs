const X: CardExtras = CardExtras {
    x_symbols: 1,
    ..CardExtras::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE_OR_PLANESWALKER),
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
