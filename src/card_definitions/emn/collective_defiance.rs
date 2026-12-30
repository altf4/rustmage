pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player replaces their hand",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            program: &[
                Instruction::Discard {
                    players: PlayerSet::Targeted,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::Count),
                },
                Instruction::Draw(PlayerSet::Targeted, AmountValue::MovedCount),
            ],
        },
        SpellMode {
            text: "Deal 4 to target creature",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[Instruction::damage(4)],
        },
        SpellMode {
            text: "Target player replaces their hand + Deal 4 to target creature",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::Discard {
                    players: PlayerSet::Targeted,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::Count),
                },
                Instruction::Draw(PlayerSet::Targeted, AmountValue::MovedCount),
                Instruction::SelectGroup(1),
                Instruction::damage(4),
            ],
        },
        SpellMode {
            text: "Deal 3 to target opponent or planeswalker",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ]))),
            program: &[Instruction::damage(3)],
        },
        SpellMode {
            text: "Target player replaces their hand + Deal 3 to target opponent or planeswalker",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::Union(&[
                    TargetRule::OPPONENT,
                    TargetRule::PLANESWALKER,
                ])),
            ]),
            program: &[
                Instruction::Discard {
                    players: PlayerSet::Targeted,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::Count),
                },
                Instruction::Draw(PlayerSet::Targeted, AmountValue::MovedCount),
                Instruction::SelectGroup(1),
                Instruction::damage(3),
            ],
        },
        SpellMode {
            text: "Deal 4 to target creature + Deal 3 to target opponent or planeswalker",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::Union(&[
                    TargetRule::OPPONENT,
                    TargetRule::PLANESWALKER,
                ])),
            ]),
            program: &[
                Instruction::damage(4),
                Instruction::SelectGroup(1),
                Instruction::damage(3),
            ],
        },
        SpellMode {
            text: "Target player replaces their hand + Deal 4 to target creature + Deal 3 to target opponent or planeswalker",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::Union(&[
                    TargetRule::OPPONENT,
                    TargetRule::PLANESWALKER,
                ])),
            ]),
            program: &[
                Instruction::Discard {
                    players: PlayerSet::Targeted,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::Count),
                },
                Instruction::Draw(PlayerSet::Targeted, AmountValue::MovedCount),
                Instruction::SelectGroup(1),
                Instruction::damage(4),
                Instruction::SelectGroup(2),
                Instruction::damage(3),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2, 1, 2, 2, 3]),
    mode_costs: Some(&[
        generic(1),
        generic(1),
        generic(2),
        generic(1),
        generic(2),
        generic(2),
        generic(3),
    ]),
    ..CardRules::EMPTY
};
