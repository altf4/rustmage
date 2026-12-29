pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::up_to(usize::MAX, TargetRule::CREATURE_OR_PLANESWALKER),
        ]),
        &[
            Instruction::TargetGroupExactlyX(1),
            Instruction::power_damage(&[0], 1),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
