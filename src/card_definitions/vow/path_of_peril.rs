pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyManaValue {
            kinds: CREATURE_KIND,
            maximum: AmountValue::Fixed(2),
        }],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Black]),
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Destroy,
            )],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
