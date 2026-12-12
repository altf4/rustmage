pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::IsDayNight(DayNight::Night)),
                minimum: 1,
                skip: 1,
            },
            Instruction::GrowTargetGroup {
                group: 0,
                power: 2,
                toughness: 0,
            },
            Instruction::CreaturePowerDamageBatch {
                source: 0,
                recipients: CreaturePowerDamageRecipients::TargetGroup(1),
            },
        ],
    ),
    ..CardRules::EMPTY
};
