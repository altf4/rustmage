const CREATURE: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::gain_life(2),
            Instruction::IfKicked { skip: 2 },
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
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
                base: &TargetRule::in_your_graveyard(PERMANENT_KINDS),
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
