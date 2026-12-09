pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal damage to a creature or planeswalker",
            targets: one(object(1 | 64)),
            program: &[Instruction::DamageScaled(AmountValue::Stat(
                StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                }),
            ))],
        },
        SpellMode {
            text: "Create two Phyrexian Mites",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card(6677),
                amount: 2,
                tapped: false,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
