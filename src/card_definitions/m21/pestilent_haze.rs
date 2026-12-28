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
            program: &[Instruction::RemovePermanentGroupCounters {
                filters: &[BattlefieldFilter {
                    kinds: 64,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                kind: CounterKind::Loyalty,
                amount: 2,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
