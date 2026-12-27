pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Exile,
            Instruction::ChooseControlledPermanentForCounters {
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: PLANESWALKER_KIND as u8,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                kind: CounterKind::Loyalty,
                amount: AmountValue::Fixed(2),
            },
        ],
    ),
    ..CardRules::EMPTY
};
