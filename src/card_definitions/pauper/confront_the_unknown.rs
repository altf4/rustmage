pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5296),
                amount: 1,
                tapped: false,
            },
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
