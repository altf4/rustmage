pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Shrink creatures",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(BattlefieldGroup::CREATURES, -2, -2)],
        },
        SpellMode {
            text: "Remove loyalty",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    kinds: 64,
                    ..BattlefieldFilter::ANY
                }]),
                BattlefieldGroupEffect::RemoveCounters {
                    kind: CounterKind::Loyalty,
                    amount: 2,
                },
            )],
        },
    ]),
    ..CardRules::EMPTY
};
