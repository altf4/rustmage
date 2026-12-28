pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::TreasureManaSpent,
                minimum: 1,
                skip: 2,
            },
            Instruction::RevealHandDiscard { excluded_kinds: 2 },
            Instruction::Skip(1),
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    ),

    ..CardRules::EMPTY
};
