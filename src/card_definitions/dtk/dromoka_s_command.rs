pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Prevent all damage target instant or sorcery spell would deal this turn. Target player sacrifices an enchantment.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::spell(INSTANT_OR_SORCERY)),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::PreventDamageFromTargetSpellThisTurn,
                Instruction::SelectGroup(1),
                Instruction::sacrifice(
                    PlayerSet::Targeted,
                    SacrificeFilter {
                        kinds: ENCHANTMENT_KIND,
                        ..SacrificeFilter::ANY
                    },
                    1,
                ),
            ],
        },
        SpellMode {
            text: "Prevent all damage target instant or sorcery spell would deal this turn. Put a +1/+1 counter on target creature.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::spell(INSTANT_OR_SORCERY)),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::PreventDamageFromTargetSpellThisTurn,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        },
        SpellMode {
            text: "Prevent all damage target instant or sorcery spell would deal this turn. Target creature you control fights target creature you don't control.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::spell(INSTANT_OR_SORCERY)),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[
                Instruction::PreventDamageFromTargetSpellThisTurn,
                Instruction::Fight {
                    source: 1,
                    recipient: 2,
                },
            ],
        },
        SpellMode {
            text: "Target player sacrifices an enchantment. Put a +1/+1 counter on target creature.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::sacrifice(
                    PlayerSet::Targeted,
                    SacrificeFilter {
                        kinds: ENCHANTMENT_KIND,
                        ..SacrificeFilter::ANY
                    },
                    1,
                ),
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        },
        SpellMode {
            text: "Target player sacrifices an enchantment. Target creature you control fights target creature you don't control.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[
                Instruction::sacrifice(
                    PlayerSet::Targeted,
                    SacrificeFilter {
                        kinds: ENCHANTMENT_KIND,
                        ..SacrificeFilter::ANY
                    },
                    1,
                ),
                Instruction::Fight {
                    source: 1,
                    recipient: 2,
                },
            ],
        },
        SpellMode {
            text: "Put a +1/+1 counter on target creature. Target creature you control fights target creature you don't control.",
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
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
