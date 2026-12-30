use rustmage_core::cards::authored::ModalMaterialCost;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Choose an instant or sorcery to discard",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: PERMANENT_KINDS,
            }],
        },
        SpellMode {
            text: "Target creature gets -2/-2",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program: &[Instruction::grow(Subject::Targets, -2, -2)],
        },
        SpellMode {
            text: "Choose an instant or sorcery to discard + Target creature gets -2/-2",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::OPPONENT),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::RevealHandDiscard {
                    excluded_kinds: PERMANENT_KINDS,
                },
                Instruction::SelectGroup(1),
                Instruction::grow(Subject::Targets, -2, -2),
            ],
        },
        SpellMode {
            text: "Target opponent loses 2 life and you gain 2",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            program: &[
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        },
        SpellMode {
            text: "Choose an instant or sorcery to discard + Target opponent loses 2 life and you gain 2",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::OPPONENT),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::RevealHandDiscard {
                    excluded_kinds: PERMANENT_KINDS,
                },
                Instruction::SelectGroup(1),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        },
        SpellMode {
            text: "Target creature gets -2/-2 + Target opponent loses 2 life and you gain 2",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::grow(Subject::Targets, -2, -2),
                Instruction::SelectGroup(1),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        },
        SpellMode {
            text: "Choose an instant or sorcery to discard + Target creature gets -2/-2 + Target opponent loses 2 life and you gain 2",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::OPPONENT),
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::RevealHandDiscard {
                    excluded_kinds: PERMANENT_KINDS,
                },
                Instruction::SelectGroup(1),
                Instruction::grow(Subject::Targets, -2, -2),
                Instruction::SelectGroup(2),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2, 1, 2, 2, 3]),
    mode_material_cost: Some(ModalMaterialCost::DiscardCard),
    ..CardRules::EMPTY
};
