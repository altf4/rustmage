pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(1),
                    AmountValue::Stat(StatValue::NamedCount {
                        filter: CountFilter {
                            zone: CountZone::Graveyard,
                            relation: -1,
                            kind: 0,
                            exclude: 0,
                            subtype: None,
                            basic: false,
                            other: false,
                            cards_only: true,
                        },
                        name: "Kjeldoran War Cry",
                    }),
                ]),
                keywords: Keywords::NONE,
            },
        )],
    ),
    ..CardRules::EMPTY
};
