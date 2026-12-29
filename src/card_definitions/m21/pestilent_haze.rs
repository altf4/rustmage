pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Shrink creatures",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_creatures(CreatureSet::ALL, -2, -2)],
        },
        SpellMode {
            text: "Remove loyalty",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                &[BattlefieldFilter {
                    kinds: 64,
                    ..BattlefieldFilter::ANY
                }],
                BattlefieldGroupEffect::RemoveCounters {
                    kind: CounterKind::Loyalty,
                    amount: 2,
                },
            )],
        },
    ]),
    ..CardRules::EMPTY
};
