pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    INSTANT_OR_SORCERY,
                ))),
                minimum: 2,
                skip: 2,
            },
            Instruction::RevealTargetLibraryCastFreeElseGraveyard {
                cards: 7,
                casts: 2,
                spell_kinds: INSTANT_OR_SORCERY,
            },
            Instruction::Skip(1),
            Instruction::RevealTargetLibraryCastFreeElseGraveyard {
                cards: 7,
                casts: 1,
                spell_kinds: INSTANT_OR_SORCERY,
            },
        ],
    ),
    ..CardRules::EMPTY
};
