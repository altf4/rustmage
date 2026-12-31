pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Warrior"),
                    ..CountFilter::controlled(0)
                })),
                minimum: 1,
                skip: 1,
            },
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
