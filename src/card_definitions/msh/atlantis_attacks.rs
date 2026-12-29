// Directly authored from the full pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player creates a 6/5 blue Leviathan creature token with hexproof.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Targeted,
                token: Card::MshLeviathanToken,
                amount: AmountValue::Fixed(1),
                tapped: false,
            }],
        },
        SpellMode {
            text: "Return one or two target nonland permanents to their owners’ hands.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::NONLAND_PERMANENT,
                min: 1,
                max: 2,
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Both, in printed order.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec {
                    rule: TargetRule::NONLAND_PERMANENT,
                    min: 1,
                    max: 2,
                },
            ]),
            program: &[
                Instruction::CreateTokens {
                    players: PlayerSet::Targeted,
                    token: Card::MshLeviathanToken,
                    amount: AmountValue::Fixed(1),
                    tapped: false,
                },
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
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
