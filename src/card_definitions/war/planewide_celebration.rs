const CITIZEN: Instruction = Instruction::create_tokens(Card::from_catalogue_id(11161), 1);
const RETURN_TARGET: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(PERMANENT_KINDS));
const PROLIFERATE: Instruction = Instruction::Proliferate(AmountValue::Fixed(1));
const GAIN_LIFE: Instruction = Instruction::gain_life(4);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Create a Citizen, Create a Citizen, Create a Citizen, Create a Citizen",
            &[CITIZEN, CITIZEN, CITIZEN, CITIZEN],
        ),
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Create a Citizen, Return a permanent card",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                CITIZEN,
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
            ],
        },
        SpellMode::untargeted(
            "Create a Citizen, Create a Citizen, Create a Citizen, Proliferate",
            &[CITIZEN, CITIZEN, CITIZEN, PROLIFERATE],
        ),
        SpellMode::untargeted(
            "Create a Citizen, Create a Citizen, Create a Citizen, Gain 4 life",
            &[CITIZEN, CITIZEN, CITIZEN, GAIN_LIFE],
        ),
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Return a permanent card, Return a permanent card",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                CITIZEN,
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Return a permanent card, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Return a permanent card, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                GAIN_LIFE,
            ],
        },
        SpellMode::untargeted(
            "Create a Citizen, Create a Citizen, Proliferate, Proliferate",
            &[CITIZEN, CITIZEN, PROLIFERATE, PROLIFERATE],
        ),
        SpellMode::untargeted(
            "Create a Citizen, Create a Citizen, Proliferate, Gain 4 life",
            &[CITIZEN, CITIZEN, PROLIFERATE, GAIN_LIFE],
        ),
        SpellMode::untargeted(
            "Create a Citizen, Create a Citizen, Gain 4 life, Gain 4 life",
            &[CITIZEN, CITIZEN, GAIN_LIFE, GAIN_LIFE],
        ),
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Return a permanent card, Return a permanent card",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET, RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(2),
                Instruction::RETURN_TO_HAND,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Return a permanent card, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Return a permanent card, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Proliferate, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Proliferate, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Gain 4 life, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                GAIN_LIFE,
                GAIN_LIFE,
            ],
        },
        SpellMode::untargeted(
            "Create a Citizen, Proliferate, Proliferate, Proliferate",
            &[CITIZEN, PROLIFERATE, PROLIFERATE, PROLIFERATE],
        ),
        SpellMode::untargeted(
            "Create a Citizen, Proliferate, Proliferate, Gain 4 life",
            &[CITIZEN, PROLIFERATE, PROLIFERATE, GAIN_LIFE],
        ),
        SpellMode::untargeted(
            "Create a Citizen, Proliferate, Gain 4 life, Gain 4 life",
            &[CITIZEN, PROLIFERATE, GAIN_LIFE, GAIN_LIFE],
        ),
        SpellMode::untargeted(
            "Create a Citizen, Gain 4 life, Gain 4 life, Gain 4 life",
            &[CITIZEN, GAIN_LIFE, GAIN_LIFE, GAIN_LIFE],
        ),
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Return a permanent card, Return a permanent card",
            targets: TargetPlan::Groups(&[
                RETURN_TARGET,
                RETURN_TARGET,
                RETURN_TARGET,
                RETURN_TARGET,
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(2),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(3),
                Instruction::RETURN_TO_HAND,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Return a permanent card, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(2),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Return a permanent card, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(2),
                Instruction::RETURN_TO_HAND,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Proliferate, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Proliferate, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Gain 4 life, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
                GAIN_LIFE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Proliferate, Proliferate, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
                PROLIFERATE,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Proliferate, Proliferate, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
                PROLIFERATE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Proliferate, Gain 4 life, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                PROLIFERATE,
                GAIN_LIFE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Gain 4 life, Gain 4 life, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::RETURN_TO_HAND,
                GAIN_LIFE,
                GAIN_LIFE,
                GAIN_LIFE,
            ],
        },
        SpellMode::untargeted(
            "Proliferate, Proliferate, Proliferate, Proliferate",
            &[PROLIFERATE, PROLIFERATE, PROLIFERATE, PROLIFERATE],
        ),
        SpellMode::untargeted(
            "Proliferate, Proliferate, Proliferate, Gain 4 life",
            &[PROLIFERATE, PROLIFERATE, PROLIFERATE, GAIN_LIFE],
        ),
        SpellMode::untargeted(
            "Proliferate, Proliferate, Gain 4 life, Gain 4 life",
            &[PROLIFERATE, PROLIFERATE, GAIN_LIFE, GAIN_LIFE],
        ),
        SpellMode::untargeted(
            "Proliferate, Gain 4 life, Gain 4 life, Gain 4 life",
            &[PROLIFERATE, GAIN_LIFE, GAIN_LIFE, GAIN_LIFE],
        ),
        SpellMode::untargeted(
            "Gain 4 life, Gain 4 life, Gain 4 life, Gain 4 life",
            &[GAIN_LIFE, GAIN_LIFE, GAIN_LIFE, GAIN_LIFE],
        ),
    ]),
    mode_counts: Some(&[4; 35]),
    ..CardRules::EMPTY
};
