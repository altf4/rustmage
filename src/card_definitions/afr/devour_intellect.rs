pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::TreasureManaSpent,
                minimum: 1,
                skip: 2,
            },
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            },
            Instruction::Skip(1),
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    ),

    ..CardRules::EMPTY
};
