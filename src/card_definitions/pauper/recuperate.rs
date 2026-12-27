pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "You gain 6 life.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 6)],
        },
        SpellMode {
            text: "Prevent the next 6 damage that would be dealt to target creature this turn.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(6),
            }],
        },
    ]),
    ..CardRules::EMPTY
};
