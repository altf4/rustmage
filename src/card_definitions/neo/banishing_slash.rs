pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                object(16 | 32),
                TargetRule::Object(ObjectTarget {
                    kinds: 1,
                    tapped: true,
                    ..ObjectTarget::ANY
                }),
            ]),
        ),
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
            Instruction::create_tokens(Card::from_catalogue_id(7493), 1),
        ],
    ),
    ..CardRules::EMPTY
};
