pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
            TargetSpec::one(TargetRule::Grouped {
                base: &object(2),
                constraint: TargetGroupConstraint::ControllerOfPlayerGroup(0),
            }),
        ]),
        &[
            Instruction::SelectGroup(1),
            Instruction::Destroy,
            Instruction::SelectGroup(0),
            // An illegal player target supplies no controlled creatures.
            Instruction::IfAmountAtLeast {
                value: AmountValue::TargetPlayerCreatureCount,
                minimum: 1,
                skip: 2,
            },
            Instruction::DamageBattlefieldAndTargets {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: None,
                amount: 1,
                target_amount: 3,
            },
            Instruction::Skip(1),
            Instruction::Damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
