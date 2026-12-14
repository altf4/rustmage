pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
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
            Instruction::SelectGroup(0),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledSnow(0)),
                minimum: 3,
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 0,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
