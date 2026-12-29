const TREASURE: Card = Card::from_catalogue_id(5302);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::CREATURE),
        &[
            Instruction::create_tokens(TREASURE, 1),
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Treasure"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                power: 2,
                toughness: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
