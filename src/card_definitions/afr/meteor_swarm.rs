const X: CardExtras = CardExtras {
    x_symbols: 1,
    ..CardExtras::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: usize::MAX,
        }),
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
