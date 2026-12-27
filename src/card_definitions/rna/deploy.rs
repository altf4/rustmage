pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card(5266),
                amount: 2,
                tapped: false,
            },
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            ),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11179)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
