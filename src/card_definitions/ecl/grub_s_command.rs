// Direct typed behavior from complete Oracle and pinned XMage sources.
// Six unordered pairs preserve printed order and independent target groups.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a token that is a copy of target Goblin you control. Creatures target player controls get +1/+1 and gain haste until end of turn.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Goblin"),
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
                Instruction::affect_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    BattlefieldGroupEffect::Modify {
                        power: 1,
                        toughness: 1,
                        amount: AmountValue::Fixed(1),
                        keywords: Keywords::HASTE,
                    },
                ),
            ],
        },
        SpellMode {
            text: "Create a token that is a copy of target Goblin you control. Destroy target artifact or creature.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Goblin"),
                }),
                TargetSpec::one(object(1 | 16)),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::CreateCopyToken {
                    subject: Subject::Targets,
                    amount: 1,
                },
                Instruction::SelectGroup(1),
                Instruction::Destroy,
            ],
        },
        SpellMode {
            text: "Create a token that is a copy of target Goblin you control. Target player mills five cards and puts each Goblin card milled this way into their hand.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Goblin"),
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
                Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(5)),
                Instruction::SelectTargetPlayerMilled(MilledSelectionSpec {
                    filter: MilledFilter::KindsOrSubtype {
                        kinds: 0,
                        subtype: "Goblin",
                    },
                    count: MilledCount::All,
                    destination: MilledDestination::Hand,
                }),
            ],
        },
        SpellMode {
            text: "Creatures target player controls get +1/+1 and gain haste until end of turn. Destroy target artifact or creature.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(object(1 | 16)),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::affect_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    BattlefieldGroupEffect::Modify {
                        power: 1,
                        toughness: 1,
                        amount: AmountValue::Fixed(1),
                        keywords: Keywords::HASTE,
                    },
                ),
                Instruction::SelectGroup(1),
                Instruction::Destroy,
            ],
        },
        SpellMode {
            text: "Creatures target player controls get +1/+1 and gain haste until end of turn. Target player mills five cards and puts each Goblin card milled this way into their hand.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::affect_group(
                    BattlefieldGroup::ControlledBy {
                        players: PlayerSet::Targeted,
                        kinds: 1,
                    },
                    BattlefieldGroupEffect::Modify {
                        power: 1,
                        toughness: 1,
                        amount: AmountValue::Fixed(1),
                        keywords: Keywords::HASTE,
                    },
                ),
                Instruction::SelectGroup(1),
                Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(5)),
                Instruction::SelectTargetPlayerMilled(MilledSelectionSpec {
                    filter: MilledFilter::KindsOrSubtype {
                        kinds: 0,
                        subtype: "Goblin",
                    },
                    count: MilledCount::All,
                    destination: MilledDestination::Hand,
                }),
            ],
        },
        SpellMode {
            text: "Destroy target artifact or creature. Target player mills five cards and puts each Goblin card milled this way into their hand.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(object(1 | 16)),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::Destroy,
                Instruction::SelectGroup(1),
                Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(5)),
                Instruction::SelectTargetPlayerMilled(MilledSelectionSpec {
                    filter: MilledFilter::KindsOrSubtype {
                        kinds: 0,
                        subtype: "Goblin",
                    },
                    count: MilledCount::All,
                    destination: MilledDestination::Hand,
                }),
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
