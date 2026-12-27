pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            }),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 65,
                relation: 1,
                other: false,
                nonland: false,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            }),
        ]),
        &[
            Instruction::CreaturePowerDamageAny {
                source: 0,
                recipient: 1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Eldrazi"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                minimum: 1,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
