// Direct typed multiplicities of the two printed modes, in printed resolution order.
const DESTROY: TargetRule = TargetRule::NONLAND_PERMANENT;
const RETURN: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object(ObjectTarget {
        nonland: true,
        ..ObjectTarget::YOUR_GRAVEYARD
    }),
    predicate: &TargetPredicate::WithoutKinds(INSTANT_OR_SORCERY),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Choose no modes.",
            targets: TargetPlan::NONE,
            program: &[],
        },
        SpellMode {
            text: "Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[TargetSpec::one(RETURN)]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[TargetSpec::one(RETURN), TargetSpec::one(RETURN)]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(1),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(1),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(2),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(1),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(2),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(3),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent.",
            targets: TargetPlan::Groups(&[TargetSpec::one(DESTROY)]),
            program: &[Instruction::SelectGroup(0), Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[TargetSpec::one(DESTROY), TargetSpec::one(RETURN)]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(DESTROY),
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(2),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(DESTROY),
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(2),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(3),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Destroy target nonland permanent.",
            targets: TargetPlan::Groups(&[TargetSpec::one(DESTROY), TargetSpec::one(DESTROY)]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Destroy target nonland permanent. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
                TargetSpec::one(RETURN),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
                Instruction::SelectGroup(2),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Destroy target nonland permanent. Return target nonland permanent card from your graveyard to the battlefield. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
                TargetSpec::one(RETURN),
                TargetSpec::one(RETURN),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
                Instruction::SelectGroup(2),
                Instruction::return_targets(ReturnSpec::OWNER),
                Instruction::SelectGroup(3),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Destroy target nonland permanent. Destroy target nonland permanent.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
                Instruction::SelectGroup(2),
                Instruction::DESTROY,
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Destroy target nonland permanent. Destroy target nonland permanent. Return target nonland permanent card from your graveyard to the battlefield.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
                TargetSpec::one(RETURN),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
                Instruction::SelectGroup(2),
                Instruction::DESTROY,
                Instruction::SelectGroup(3),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Destroy target nonland permanent. Destroy target nonland permanent. Destroy target nonland permanent. Destroy target nonland permanent.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
                TargetSpec::one(DESTROY),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::DESTROY,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
                Instruction::SelectGroup(2),
                Instruction::DESTROY,
                Instruction::SelectGroup(3),
                Instruction::DESTROY,
            ],
        },
    ]),
    mode_counts: Some(&[0, 1, 2, 3, 4, 1, 2, 3, 4, 2, 3, 4, 3, 4, 4]),
    ..CardRules::EMPTY
};
