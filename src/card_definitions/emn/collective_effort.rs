// Typed rules from the complete pinned Oracle and XMage sources.
use rustmage_core::cards::authored::ModalMaterialCost;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy a creature with power four or greater",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            })),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy an enchantment",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::ENCHANTMENT)),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy a creature with power four or greater + Destroy an enchantment",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::PowerAtLeast(4),
                }),
                TargetSpec::one(TargetRule::ENCHANTMENT),
            ]),
            program: &[
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Counters on the chosen player's creatures",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::TARGET_PLAYERS_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        },
        SpellMode {
            text: "Destroy a creature with power four or greater + Counters on the chosen player's creatures",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::PowerAtLeast(4),
                }),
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
            text: "Destroy an enchantment + Counters on the chosen player's creatures",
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
            text: "Destroy a creature with power four or greater + Destroy an enchantment + Counters on the chosen player's creatures",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::PowerAtLeast(4),
                }),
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
    mode_counts: Some(&[1, 1, 2, 1, 2, 2, 3]),
    mode_material_cost: Some(ModalMaterialCost::TapPermanent(SacrificeFilter::CREATURE)),
    ..CardRules::EMPTY
};
