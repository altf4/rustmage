// Direct typed behavior from complete Oracle and pinned XMage sources.
// All six legal choices of two printed modes, in printed resolution order.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a token that is a copy of target Elf you control. Return one or two target permanent cards from your graveyard to your hand.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Elf"),
                }),
                TargetSpec {
                    rule: TargetRule::in_your_graveyard(PERMANENT_KINDS),
                    min: 1,
                    max: 2,
                },
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::CreateCopyToken {
                    subject: Subject::Targets,
                    amount: 1,
                },
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
        SpellMode {
            text: "Create a token that is a copy of target Elf you control. Destroy target creature or enchantment.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Elf"),
                }),
                TargetSpec::one(object(1 | 32)),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::CreateCopyToken {
                    subject: Subject::Targets,
                    amount: 1,
                },
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Create a token that is a copy of target Elf you control. Creatures target player controls get +3/+3 until end of turn. Untap them.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Elf"),
                }),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::CreateCopyToken {
                    subject: Subject::Targets,
                    amount: 1,
                },
                Instruction::SelectGroup(1),
                Instruction::grow_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    3,
                    3,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    BattlefieldGroupEffect::UNTAP,
                ),
            ],
        },
        SpellMode {
            text: "Return one or two target permanent cards from your graveyard to your hand. Destroy target creature or enchantment.",
            targets: TargetPlan::Groups(&[
                TargetSpec {
                    rule: TargetRule::in_your_graveyard(PERMANENT_KINDS),
                    min: 1,
                    max: 2,
                },
                TargetSpec::one(object(1 | 32)),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Return one or two target permanent cards from your graveyard to your hand. Creatures target player controls get +3/+3 until end of turn. Untap them.",
            targets: TargetPlan::Groups(&[
                TargetSpec {
                    rule: TargetRule::in_your_graveyard(PERMANENT_KINDS),
                    min: 1,
                    max: 2,
                },
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::grow_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    3,
                    3,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    BattlefieldGroupEffect::UNTAP,
                ),
            ],
        },
        SpellMode {
            text: "Destroy target creature or enchantment. Creatures target player controls get +3/+3 until end of turn. Untap them.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(object(1 | 32)),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::grow_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    3,
                    3,
                ),
                Instruction::affect_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    BattlefieldGroupEffect::UNTAP,
                ),
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
