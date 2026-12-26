const CITIZEN: Instruction = Instruction::CreateTokens {
    token: Card::from_catalogue_id(11161),
    amount: 1,
    tapped: false,
};
const RETURN_TARGET: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 0,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    predicate: &TargetPredicate::Permanent,
});
const PROLIFERATE: Instruction = Instruction::Proliferate(AmountValue::Fixed(1));
const GAIN_LIFE: Instruction = Instruction::GainLife(PlayerSet::Controller, 4);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Create a Citizen, Create a Citizen",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, CITIZEN, CITIZEN, CITIZEN],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Create a Citizen, Return a permanent card",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                CITIZEN,
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Create a Citizen, Proliferate",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, CITIZEN, CITIZEN, PROLIFERATE],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Create a Citizen, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, CITIZEN, CITIZEN, GAIN_LIFE],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Return a permanent card, Return a permanent card",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                CITIZEN,
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Return a permanent card, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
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
                Instruction::ReturnToHand,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Proliferate, Proliferate",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, CITIZEN, PROLIFERATE, PROLIFERATE],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Proliferate, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, CITIZEN, PROLIFERATE, GAIN_LIFE],
        },
        SpellMode {
            text: "Create a Citizen, Create a Citizen, Gain 4 life, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, CITIZEN, GAIN_LIFE, GAIN_LIFE],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Return a permanent card, Return a permanent card",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET, RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(2),
                Instruction::ReturnToHand,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Return a permanent card, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Return a permanent card, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Return a permanent card, Proliferate, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                CITIZEN,
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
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
                Instruction::ReturnToHand,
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
                Instruction::ReturnToHand,
                GAIN_LIFE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Create a Citizen, Proliferate, Proliferate, Proliferate",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, PROLIFERATE, PROLIFERATE, PROLIFERATE],
        },
        SpellMode {
            text: "Create a Citizen, Proliferate, Proliferate, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, PROLIFERATE, PROLIFERATE, GAIN_LIFE],
        },
        SpellMode {
            text: "Create a Citizen, Proliferate, Gain 4 life, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, PROLIFERATE, GAIN_LIFE, GAIN_LIFE],
        },
        SpellMode {
            text: "Create a Citizen, Gain 4 life, Gain 4 life, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[CITIZEN, GAIN_LIFE, GAIN_LIFE, GAIN_LIFE],
        },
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
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(2),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(3),
                Instruction::ReturnToHand,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Return a permanent card, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(2),
                Instruction::ReturnToHand,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Return a permanent card, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(2),
                Instruction::ReturnToHand,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Proliferate, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                PROLIFERATE,
                PROLIFERATE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Proliferate, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                PROLIFERATE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Return a permanent card, Gain 4 life, Gain 4 life",
            targets: TargetPlan::Groups(&[RETURN_TARGET, RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::ReturnToHand,
                GAIN_LIFE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Return a permanent card, Proliferate, Proliferate, Proliferate",
            targets: TargetPlan::Groups(&[RETURN_TARGET]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::ReturnToHand,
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
                Instruction::ReturnToHand,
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
                Instruction::ReturnToHand,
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
                Instruction::ReturnToHand,
                GAIN_LIFE,
                GAIN_LIFE,
                GAIN_LIFE,
            ],
        },
        SpellMode {
            text: "Proliferate, Proliferate, Proliferate, Proliferate",
            targets: TargetPlan::NONE,
            program: &[PROLIFERATE, PROLIFERATE, PROLIFERATE, PROLIFERATE],
        },
        SpellMode {
            text: "Proliferate, Proliferate, Proliferate, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[PROLIFERATE, PROLIFERATE, PROLIFERATE, GAIN_LIFE],
        },
        SpellMode {
            text: "Proliferate, Proliferate, Gain 4 life, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[PROLIFERATE, PROLIFERATE, GAIN_LIFE, GAIN_LIFE],
        },
        SpellMode {
            text: "Proliferate, Gain 4 life, Gain 4 life, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[PROLIFERATE, GAIN_LIFE, GAIN_LIFE, GAIN_LIFE],
        },
        SpellMode {
            text: "Gain 4 life, Gain 4 life, Gain 4 life, Gain 4 life",
            targets: TargetPlan::NONE,
            program: &[GAIN_LIFE, GAIN_LIFE, GAIN_LIFE, GAIN_LIFE],
        },
    ]),
    mode_counts: Some(&[4; 35]),
    ..CardRules::EMPTY
};
