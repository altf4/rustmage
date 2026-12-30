pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::DeclaredAttackersThisTurn),
                minimum: 1,
                skip: 1,
            },
            Instruction::create_tokens(Card(5302), 1),
        ],
    ),
    ..CardRules::EMPTY
};
