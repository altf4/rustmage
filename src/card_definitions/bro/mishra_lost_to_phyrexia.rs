const OPPONENT: TargetRule = TargetRule::Player {
    opponent_only: true,
};
const ARTIFACT_OR_WALKER: TargetRule = object(16 | 64);
const DISCARD: Instruction = Instruction::Discard(PlayerSet::Targeted, 2);
const DAMAGE: Instruction = Instruction::Damage(3);
const DESTROY: Instruction = Instruction::Destroy;
const MENACE_TRAMPLE: Instruction =
    Instruction::GrantControlledCreaturesThisTurn(Keywords::MENACE.union(Keywords::TRAMPLE));
const WEAKEN: Instruction = Instruction::GrowPlayerCreatures {
    players: PlayerSet::Opponent,
    power: -1,
    toughness: -1,
};
const POWERSTONES: Instruction = Instruction::CreateTokens {
    token: Card::from_catalogue_id(6972),
    amount: 2,
    tapped: true,
};
const MODES: &[SpellMode] = &[
    SpellMode {
        text: "Discard two; Deal 3 damage; Destroy an artifact or planeswalker",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(OPPONENT),
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(ARTIFACT_OR_WALKER),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            DISCARD,
            Instruction::SelectGroup(1),
            DAMAGE,
            Instruction::SelectGroup(2),
            DESTROY,
        ],
    },
    SpellMode {
        text: "Discard two; Deal 3 damage; Grant menace and trample",
        targets: TargetPlan::Groups(&[TargetSpec::one(OPPONENT), TargetSpec::one(TargetRule::Any)]),
        program: &[
            Instruction::SelectGroup(0),
            DISCARD,
            Instruction::SelectGroup(1),
            DAMAGE,
            MENACE_TRAMPLE,
        ],
    },
    SpellMode {
        text: "Discard two; Deal 3 damage; Weaken opposing creatures",
        targets: TargetPlan::Groups(&[TargetSpec::one(OPPONENT), TargetSpec::one(TargetRule::Any)]),
        program: &[
            Instruction::SelectGroup(0),
            DISCARD,
            Instruction::SelectGroup(1),
            DAMAGE,
            WEAKEN,
        ],
    },
    SpellMode {
        text: "Discard two; Deal 3 damage; Create two Powerstones",
        targets: TargetPlan::Groups(&[TargetSpec::one(OPPONENT), TargetSpec::one(TargetRule::Any)]),
        program: &[
            Instruction::SelectGroup(0),
            DISCARD,
            Instruction::SelectGroup(1),
            DAMAGE,
            POWERSTONES,
        ],
    },
    SpellMode {
        text: "Discard two; Destroy an artifact or planeswalker; Grant menace and trample",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(OPPONENT),
            TargetSpec::one(ARTIFACT_OR_WALKER),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            DISCARD,
            Instruction::SelectGroup(1),
            DESTROY,
            MENACE_TRAMPLE,
        ],
    },
    SpellMode {
        text: "Discard two; Destroy an artifact or planeswalker; Weaken opposing creatures",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(OPPONENT),
            TargetSpec::one(ARTIFACT_OR_WALKER),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            DISCARD,
            Instruction::SelectGroup(1),
            DESTROY,
            WEAKEN,
        ],
    },
    SpellMode {
        text: "Discard two; Destroy an artifact or planeswalker; Create two Powerstones",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(OPPONENT),
            TargetSpec::one(ARTIFACT_OR_WALKER),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            DISCARD,
            Instruction::SelectGroup(1),
            DESTROY,
            POWERSTONES,
        ],
    },
    SpellMode {
        text: "Discard two; Grant menace and trample; Weaken opposing creatures",
        targets: one(OPPONENT),
        program: &[DISCARD, MENACE_TRAMPLE, WEAKEN],
    },
    SpellMode {
        text: "Discard two; Grant menace and trample; Create two Powerstones",
        targets: one(OPPONENT),
        program: &[DISCARD, MENACE_TRAMPLE, POWERSTONES],
    },
    SpellMode {
        text: "Discard two; Weaken opposing creatures; Create two Powerstones",
        targets: one(OPPONENT),
        program: &[DISCARD, WEAKEN, POWERSTONES],
    },
    SpellMode {
        text: "Deal 3 damage; Destroy an artifact or planeswalker; Grant menace and trample",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(ARTIFACT_OR_WALKER),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            DAMAGE,
            Instruction::SelectGroup(1),
            DESTROY,
            MENACE_TRAMPLE,
        ],
    },
    SpellMode {
        text: "Deal 3 damage; Destroy an artifact or planeswalker; Weaken opposing creatures",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(ARTIFACT_OR_WALKER),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            DAMAGE,
            Instruction::SelectGroup(1),
            DESTROY,
            WEAKEN,
        ],
    },
    SpellMode {
        text: "Deal 3 damage; Destroy an artifact or planeswalker; Create two Powerstones",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(ARTIFACT_OR_WALKER),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            DAMAGE,
            Instruction::SelectGroup(1),
            DESTROY,
            POWERSTONES,
        ],
    },
    SpellMode {
        text: "Deal 3 damage; Grant menace and trample; Weaken opposing creatures",
        targets: one(TargetRule::Any),
        program: &[DAMAGE, MENACE_TRAMPLE, WEAKEN],
    },
    SpellMode {
        text: "Deal 3 damage; Grant menace and trample; Create two Powerstones",
        targets: one(TargetRule::Any),
        program: &[DAMAGE, MENACE_TRAMPLE, POWERSTONES],
    },
    SpellMode {
        text: "Deal 3 damage; Weaken opposing creatures; Create two Powerstones",
        targets: one(TargetRule::Any),
        program: &[DAMAGE, WEAKEN, POWERSTONES],
    },
    SpellMode {
        text: "Destroy an artifact or planeswalker; Grant menace and trample; Weaken opposing creatures",
        targets: one(ARTIFACT_OR_WALKER),
        program: &[DESTROY, MENACE_TRAMPLE, WEAKEN],
    },
    SpellMode {
        text: "Destroy an artifact or planeswalker; Grant menace and trample; Create two Powerstones",
        targets: one(ARTIFACT_OR_WALKER),
        program: &[DESTROY, MENACE_TRAMPLE, POWERSTONES],
    },
    SpellMode {
        text: "Destroy an artifact or planeswalker; Weaken opposing creatures; Create two Powerstones",
        targets: one(ARTIFACT_OR_WALKER),
        program: &[DESTROY, WEAKEN, POWERSTONES],
    },
    SpellMode {
        text: "Grant menace and trample; Weaken opposing creatures; Create two Powerstones",
        targets: TargetPlan::NONE,
        program: &[MENACE_TRAMPLE, WEAKEN, POWERSTONES],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(MODES)],
    }],
    deck_limit: None,
    extras: &CardExtras {
        meld_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
