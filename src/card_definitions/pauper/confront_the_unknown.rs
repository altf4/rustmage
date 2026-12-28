pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5296), 1),
            Instruction::GrowScaled {
                subject: Subject::Targets,
                power: 1,
                toughness: 1,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 16,
                    exclude: 0,
                    subtype: Some("Clue"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            },
        ],
    ),
    ..CardRules::EMPTY
};
