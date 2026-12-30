// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target creature you control, then return it under its owner's control.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::BlinkFollowingPublicMove { all_groups: false }],
        },
        SpellMode {
            text: "Deal damage equal to the greatest power among creatures you control to target creature an opponent controls.",
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::damage_amount(
                AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            )],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[
                Instruction::BlinkFollowingPublicMove { all_groups: false },
                Instruction::SelectGroup(1),
                Instruction::damage_amount(AmountValue::GreatestCreaturePower(
                    CreatureFilter::YOURS,
                )),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
