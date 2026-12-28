pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: true,
            min_mana: 0,
            max_mana: u32::MAX,
            tapped: false,
        }),
        &[
            Instruction::ReturnToHand,
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::ReturnToHand,
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 0, 0, 0],
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                min_mana: 0,
                max_mana: u32::MAX,
                tapped: false,
            }),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 0,
                    relation: -1,
                    other: false,
                    nonland: true,
                    min_mana: 0,
                    max_mana: u32::MAX,
                    tapped: false,
                },
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        kicker_additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
