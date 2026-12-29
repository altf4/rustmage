// Directly authored from the full pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target noncreature artifact.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::ARTIFACT,
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Target creature you control deals damage equal to its power to target creature an opponent controls.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[Instruction::power_damage(&[0], 1)],
        },
        SpellMode {
            text: "Both, in printed order.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::ARTIFACT,
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                }),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[Instruction::DESTROY, Instruction::power_damage(&[1], 2)],
        },
    ]),
    extras: &CardExtras {
        teamwork: Some(TeamworkSpec {
            minimum: 4,
            paid_targets: None,
            normal_modes: 3,
            paid_modes: 4,
        }),
        ..CardExtras::EMPTY
    },
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
