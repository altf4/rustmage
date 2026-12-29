pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "All creatures get -2/-0 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(BattlefieldGroup::CREATURES, -2, 0)],
        },
        SpellMode {
            text: "Tap target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
        SpellMode {
            text: "Prevent the next 1 damage that would be dealt to any target this turn.",
            targets: one(TargetRule::Any),
            program: &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
        },
    ]),
    ..CardRules::EMPTY
};
