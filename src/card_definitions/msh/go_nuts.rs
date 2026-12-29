// Directly authored from the full pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put a +1/+1 counter on target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        SpellMode {
            text: "Target creature you control fights target creature an opponent controls.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
        SpellMode {
            text: "Both, in printed order.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::Fight {
                    source: 1,
                    recipient: 2,
                },
            ],
        },
    ]),
    extras: &CardExtras {
        teamwork: Some(TeamworkSpec {
            minimum: 3,
            paid_targets: None,
            normal_modes: 3,
            paid_modes: 4,
        }),
        ..CardExtras::EMPTY
    },
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
