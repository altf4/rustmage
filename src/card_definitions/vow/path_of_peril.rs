pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyManaValue {
            kinds: 1,
            maximum: AmountValue::Fixed(2),
        }],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 4,
                colored: [1, 0, 1, 0, 0, 0],
            },
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                &[BattlefieldFilter::CREATURE],
                BattlefieldGroupEffect::Destroy,
            )],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
