pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Artifacts",
            targets: TargetPlan::NONE,
            program: &[Instruction::MoveBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 16,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exile: true,
            }],
        },
        SpellMode {
            text: "Creatures",
            targets: TargetPlan::NONE,
            program: &[Instruction::MoveBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exile: true,
            }],
        },
        SpellMode {
            text: "Enchantments",
            targets: TargetPlan::NONE,
            program: &[Instruction::MoveBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 32,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                exile: true,
            }],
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
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 16,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
            ],
        },
        SpellMode {
            text: "Artifacts and Enchantments",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 16,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 32,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
            ],
        },
        SpellMode {
            text: "Artifacts and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 16,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Creatures and Enchantments",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 32,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
            ],
        },
        SpellMode {
            text: "Creatures and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Enchantments and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 32,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Artifacts and Creatures and Enchantments",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 16,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 32,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
            ],
        },
        SpellMode {
            text: "Artifacts and Creatures and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 16,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Artifacts and Enchantments and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 16,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 32,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Creatures and Enchantments and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 32,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
        SpellMode {
            text: "Artifacts and Creatures and Enchantments and Graveyards",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 16,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 32,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: true,
                },
                Instruction::ExileGraveyard(PlayerSet::Each),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 4]),
    ..CardRules::EMPTY
};
