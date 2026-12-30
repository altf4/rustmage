pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player’s creatures gain trample",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            program: &[Instruction::grant_group(
                BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                Keywords::TRAMPLE,
            )],
        },
        SpellMode {
            text: "Deal 2 to target creature",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[Instruction::damage(2)],
        },
        SpellMode {
            text: "Target player’s creatures gain trample + Deal 2 to target creature",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::grant_group(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    Keywords::TRAMPLE,
                ),
                Instruction::SelectGroup(1),
                Instruction::damage(2),
            ],
        },
        SpellMode {
            text: "Deal 1 to each creature target opponent controls",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            program: &[Instruction::damage_group(
                BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                AmountValue::Fixed(1),
            )],
        },
        SpellMode {
            text: "Target player’s creatures gain trample + Deal 1 to each creature target opponent controls",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::grant_group(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    Keywords::TRAMPLE,
                ),
                Instruction::SelectGroup(1),
                Instruction::damage_group(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    AmountValue::Fixed(1),
                ),
            ],
        },
        SpellMode {
            text: "Deal 2 to target creature + Deal 1 to each creature target opponent controls",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::damage(2),
                Instruction::SelectGroup(1),
                Instruction::damage_group(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    AmountValue::Fixed(1),
                ),
            ],
        },
        SpellMode {
            text: "Target player’s creatures gain trample + Deal 2 to target creature + Deal 1 to each creature target opponent controls",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::grant_group(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    Keywords::TRAMPLE,
                ),
                Instruction::SelectGroup(1),
                Instruction::damage(2),
                Instruction::SelectGroup(2),
                Instruction::damage_group(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    AmountValue::Fixed(1),
                ),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2, 1, 2, 2, 3]),
    mode_costs: Some(&[
        generic(2),
        generic(2),
        generic(3),
        generic(2),
        generic(3),
        generic(3),
        generic(4),
    ]),
    ..CardRules::EMPTY
};
