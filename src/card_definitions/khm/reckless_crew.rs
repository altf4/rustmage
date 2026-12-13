pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::from_catalogue_id(9300),
                amount: AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Vehicle"),
                        other: false,
                        basic: false,
                        cards_only: false,
                    })),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 0,
                        exclude: 0,
                        subtype: Some("Equipment"),
                        other: false,
                        basic: false,
                        cards_only: false,
                    })),
                ]),
                tapped: false,
            },
            Instruction::MayAttachEquipmentToRememberedEntrants,
        ],
    ),
    ..CardRules::EMPTY
};
