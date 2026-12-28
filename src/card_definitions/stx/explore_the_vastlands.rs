pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::EachRevealLibraryToHand {
                look: 5,
                kind_groups: [2, 4 | 8],
            },
            Instruction::GainLife(PlayerSet::Each, AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
