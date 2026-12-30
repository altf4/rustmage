pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::from_catalogue_id(9300),
                amount: AmountValue::Sum(&[
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Vehicle"),
                        ..CountFilter::controlled(0)
                    })),
                    AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Equipment"),
                        ..CountFilter::controlled(0)
                    })),
                ]),
                tapped: false,
            },
            Instruction::MayAttachEquipmentToRememberedEntrants,
        ],
    ),
    ..CardRules::EMPTY
};
