// Direct typed behavior from complete Oracle and pinned XMage sources.
// The six modes enumerate every legal unordered choice of two printed modes.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a token that is a copy of target Merfolk you control. Creatures target player controls gain lifelink until end of turn.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Merfolk"),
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
                Instruction::grant_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    Keywords::LIFELINK,
                ),
            ],
        },
        SpellMode {
            text: "Create a token that is a copy of target Merfolk you control. Target player draws a card.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Merfolk"),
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
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
            ],
        },
        SpellMode {
            text: "Create a token that is a copy of target Merfolk you control. Tap target creature. Put a stun counter on it.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Merfolk"),
                }),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::CreateCopyToken {
                    subject: Subject::Targets,
                    amount: 1,
                },
                Instruction::SelectGroup(1),
                Instruction::Tap,
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
        SpellMode {
            text: "Creatures target player controls gain lifelink until end of turn. Target player draws a card.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::grant_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    Keywords::LIFELINK,
                ),
                Instruction::SelectGroup(1),
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
            ],
        },
        SpellMode {
            text: "Creatures target player controls gain lifelink until end of turn. Tap target creature. Put a stun counter on it.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::grant_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    Keywords::LIFELINK,
                ),
                Instruction::SelectGroup(1),
                Instruction::Tap,
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
        SpellMode {
            text: "Target player draws a card. Tap target creature. Put a stun counter on it.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
                Instruction::SelectGroup(1),
                Instruction::Tap,
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
