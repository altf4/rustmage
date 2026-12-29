// Direct typed finite mode combinations; payment precedes the separate reflexive trigger.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH.union(Keywords::FIRST_STRIKE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesTapped,
            &[Instruction::PayXReflexiveLimited {
                ability: 1,
                maximum: 3,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::Modal {
                modes: &[
                    SpellMode::no_modes("Choose no modes"),
                    SpellMode {
                        text: "Net",
                        targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::CREATURE)]),
                        program: &[
                            Instruction::SelectGroup(0),
                            Instruction::prevent_blocking(Subject::Targets),
                        ],
                    },
                    SpellMode {
                        text: "Explosive",
                        targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::PLAYER)]),
                        program: &[Instruction::SelectGroup(0), Instruction::damage(2)],
                    },
                    SpellMode {
                        text: "Net + Explosive",
                        targets: TargetPlan::Groups(&[
                            TargetSpec::one(TargetRule::CREATURE),
                            TargetSpec::one(TargetRule::PLAYER),
                        ]),
                        program: &[
                            Instruction::SelectGroup(0),
                            Instruction::prevent_blocking(Subject::Targets),
                            Instruction::SelectGroup(1),
                            Instruction::damage(2),
                        ],
                    },
                    SpellMode::untargeted(
                        "Boomerang",
                        &[Instruction::discard(1), Instruction::draw(1)],
                    ),
                    SpellMode {
                        text: "Net + Boomerang",
                        targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::CREATURE)]),
                        program: &[
                            Instruction::SelectGroup(0),
                            Instruction::prevent_blocking(Subject::Targets),
                            Instruction::discard(1),
                            Instruction::draw(1),
                        ],
                    },
                    SpellMode {
                        text: "Explosive + Boomerang",
                        targets: TargetPlan::Groups(&[TargetSpec::one(TargetRule::PLAYER)]),
                        program: &[
                            Instruction::SelectGroup(0),
                            Instruction::damage(2),
                            Instruction::discard(1),
                            Instruction::draw(1),
                        ],
                    },
                    SpellMode {
                        text: "Net + Explosive + Boomerang",
                        targets: TargetPlan::Groups(&[
                            TargetSpec::one(TargetRule::CREATURE),
                            TargetSpec::one(TargetRule::PLAYER),
                        ]),
                        program: &[
                            Instruction::SelectGroup(0),
                            Instruction::prevent_blocking(Subject::Targets),
                            Instruction::SelectGroup(1),
                            Instruction::damage(2),
                            Instruction::discard(1),
                            Instruction::draw(1),
                        ],
                    },
                ],
                selection: ModeSelection::UpToX(&[0, 1, 1, 2, 1, 2, 2, 3]),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
