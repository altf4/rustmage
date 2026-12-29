// Complete printed behavior; mode combinations resolve in printed order.
// Base mana, identity and format metadata come from the pinned card facts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy artifact",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy enchantment",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy artifact + Destroy enchantment",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::ARTIFACT),
                TargetSpec::one(TargetRule::ENCHANTMENT),
            ]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Counters on selected player creatures",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        },
        SpellMode {
            text: "Destroy artifact + Counters on selected player creatures",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::ARTIFACT),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::put_group_counters(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    CounterKind::PlusOne,
                    1,
                ),
            ],
        },
        SpellMode {
            text: "Destroy enchantment + Counters on selected player creatures",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::ENCHANTMENT),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::put_group_counters(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    CounterKind::PlusOne,
                    1,
                ),
            ],
        },
        SpellMode {
            text: "Destroy artifact + Destroy enchantment + Counters on selected player creatures",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::ARTIFACT),
                TargetSpec::one(TargetRule::ENCHANTMENT),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
                Instruction::SelectGroup(2),
                Instruction::put_group_counters(
                    BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                    CounterKind::PlusOne,
                    1,
                ),
            ],
        },
    ]),
    mode_costs: Some(&[
        generic(1),
        generic(1),
        generic(2),
        generic(1),
        generic(2),
        generic(2),
        generic(3),
    ]),
    mode_counts: Some(&[1, 1, 2, 1, 2, 2, 3]),
    ..CardRules::EMPTY
};
