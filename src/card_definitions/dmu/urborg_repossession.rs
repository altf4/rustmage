const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(CREATURE),
        &[
            Instruction::ReturnToHand,
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::ReturnToHand,
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 1,
        }),
        kicked_targets: Some(TargetPlan::Groups(&[
            CREATURE,
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: 0,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    predicate: &TargetPredicate::Permanent,
                },
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
