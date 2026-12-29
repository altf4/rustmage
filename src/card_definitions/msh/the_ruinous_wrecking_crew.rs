// Captured cast X bounds the entry trigger independently of counters or source presence.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        x_symbols: 1,
        x_entry_counters: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Choose no modes",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Rummage",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::discard(1), Instruction::draw(1)],
                },
                SpellMode {
                    text: "Lose 2 life",
                    targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::OPPONENT)]),
                    program: &[
                        Instruction::SelectGroup(0),
                        Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                    ],
                },
                SpellMode {
                    text: "Rummage + Lose 2 life",
                    targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::OPPONENT)]),
                    program: &[
                        Instruction::discard(1),
                        Instruction::draw(1),
                        Instruction::SelectGroup(0),
                        Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                    ],
                },
                SpellMode {
                    text: "Destroy token",
                    targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::Filtered {
                        base: &TargetRule::PERMANENT,
                        predicate: &TargetPredicate::Token,
                    })]),
                    program: &[Instruction::SelectGroup(0), Instruction::DESTROY],
                },
                SpellMode {
                    text: "Rummage + Destroy token",
                    targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::Filtered {
                        base: &TargetRule::PERMANENT,
                        predicate: &TargetPredicate::Token,
                    })]),
                    program: &[
                        Instruction::discard(1),
                        Instruction::draw(1),
                        Instruction::SelectGroup(0),
                        Instruction::DESTROY,
                    ],
                },
                SpellMode {
                    text: "Lose 2 life + Destroy token",
                    targets: TargetPlan::Groups(&[
                        TargetSpec::one(TargetRule::OPPONENT),
                        TargetSpec::one(TargetRule::Filtered {
                            base: &TargetRule::PERMANENT,
                            predicate: &TargetPredicate::Token,
                        }),
                    ]),
                    program: &[
                        Instruction::SelectGroup(0),
                        Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                        Instruction::SelectGroup(1),
                        Instruction::DESTROY,
                    ],
                },
                SpellMode {
                    text: "Rummage + Lose 2 life + Destroy token",
                    targets: TargetPlan::Groups(&[
                        TargetSpec::one(TargetRule::OPPONENT),
                        TargetSpec::one(TargetRule::Filtered {
                            base: &TargetRule::PERMANENT,
                            predicate: &TargetPredicate::Token,
                        }),
                    ]),
                    program: &[
                        Instruction::discard(1),
                        Instruction::draw(1),
                        Instruction::SelectGroup(0),
                        Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                        Instruction::SelectGroup(1),
                        Instruction::DESTROY,
                    ],
                },
                SpellMode {
                    text: "Each player sacrifices",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::sacrifice(
                        PlayerSet::Each,
                        SacrificeFilter::CREATURE,
                        1,
                    )],
                },
                SpellMode {
                    text: "Rummage + Each player sacrifices",
                    targets: TargetPlan::NONE,
                    program: &[
                        Instruction::discard(1),
                        Instruction::draw(1),
                        Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
                    ],
                },
                SpellMode {
                    text: "Lose 2 life + Each player sacrifices",
                    targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::OPPONENT)]),
                    program: &[
                        Instruction::SelectGroup(0),
                        Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                        Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
                    ],
                },
                SpellMode {
                    text: "Rummage + Lose 2 life + Each player sacrifices",
                    targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::OPPONENT)]),
                    program: &[
                        Instruction::discard(1),
                        Instruction::draw(1),
                        Instruction::SelectGroup(0),
                        Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                        Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
                    ],
                },
                SpellMode {
                    text: "Destroy token + Each player sacrifices",
                    targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::Filtered {
                        base: &TargetRule::PERMANENT,
                        predicate: &TargetPredicate::Token,
                    })]),
                    program: &[
                        Instruction::SelectGroup(0),
                        Instruction::DESTROY,
                        Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
                    ],
                },
                SpellMode {
                    text: "Rummage + Destroy token + Each player sacrifices",
                    targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::Filtered {
                        base: &TargetRule::PERMANENT,
                        predicate: &TargetPredicate::Token,
                    })]),
                    program: &[
                        Instruction::discard(1),
                        Instruction::draw(1),
                        Instruction::SelectGroup(0),
                        Instruction::DESTROY,
                        Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
                    ],
                },
                SpellMode {
                    text: "Lose 2 life + Destroy token + Each player sacrifices",
                    targets: TargetPlan::Groups(&[
                        TargetSpec::one(TargetRule::OPPONENT),
                        TargetSpec::one(TargetRule::Filtered {
                            base: &TargetRule::PERMANENT,
                            predicate: &TargetPredicate::Token,
                        }),
                    ]),
                    program: &[
                        Instruction::SelectGroup(0),
                        Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                        Instruction::SelectGroup(1),
                        Instruction::DESTROY,
                        Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
                    ],
                },
                SpellMode {
                    text: "Rummage + Lose 2 life + Destroy token + Each player sacrifices",
                    targets: TargetPlan::Groups(&[
                        TargetSpec::one(TargetRule::OPPONENT),
                        TargetSpec::one(TargetRule::Filtered {
                            base: &TargetRule::PERMANENT,
                            predicate: &TargetPredicate::Token,
                        }),
                    ]),
                    program: &[
                        Instruction::discard(1),
                        Instruction::draw(1),
                        Instruction::SelectGroup(0),
                        Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                        Instruction::SelectGroup(1),
                        Instruction::DESTROY,
                        Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 1),
                    ],
                },
            ],
            selection: ModeSelection::UpToX(&[0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4]),
        }],
    }],
    ..CardRules::EMPTY
};
