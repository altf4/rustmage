pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Union(&[
                object(16 | 32),
                TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: true,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
            ]),
            min: 0,
            max: 1,
        }),
        &[
            Instruction::Destroy,
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 16,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                minimum: 1,
                skip: 2,
            },
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 32,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                minimum: 1,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(7493),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
