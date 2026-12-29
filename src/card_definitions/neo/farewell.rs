pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Artifacts",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter::ARTIFACT]),
                BattlefieldGroupEffect::Exile,
            )],
        },
        SpellMode {
            text: "Creatures",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Exile,
            )],
        },
        SpellMode {
            text: "Enchantments",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
                BattlefieldGroupEffect::Exile,
            )],
        },
        SpellMode {
            text: "Graveyards",
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileGraveyard(PlayerSet::Each)],
        },
        SpellMode {
            text: "Artifacts and Creatures",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ARTIFACT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::CREATURES,
                    BattlefieldGroupEffect::Exile,
                ),
            ],
        },
        SpellMode {
            text: "Artifacts and Enchantments",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ARTIFACT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
                    BattlefieldGroupEffect::Exile,
                ),
            ],
        },
        SpellMode {
            text: "Artifacts and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ARTIFACT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Creatures and Enchantments",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::CREATURES,
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
                    BattlefieldGroupEffect::Exile,
                ),
            ],
        },
        SpellMode {
            text: "Creatures and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::CREATURES,
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Enchantments and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Artifacts and Creatures and Enchantments",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ARTIFACT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::CREATURES,
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
                    BattlefieldGroupEffect::Exile,
                ),
            ],
        },
        SpellMode {
            text: "Artifacts and Creatures and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ARTIFACT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::CREATURES,
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Artifacts and Enchantments and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ARTIFACT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Creatures and Enchantments and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::CREATURES,
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Artifacts and Creatures and Enchantments and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ARTIFACT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::CREATURES,
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::Matching(&[BattlefieldFilter::ENCHANTMENT]),
                    BattlefieldGroupEffect::Exile,
                ),
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 4]),
    ..CardRules::EMPTY
};
