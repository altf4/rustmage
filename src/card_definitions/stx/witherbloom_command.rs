const TARGETS: [TargetRule; 4] = [
    TargetRule::Player {
        opponent_only: false,
    },
    TargetRule::Filtered {
        base: &TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: 2,
        },
        predicate: &TargetPredicate::WithoutKinds(1),
    },
    TargetRule::Creature,
    TargetRule::Player {
        opponent_only: true,
    },
];
const MILL: Instruction = Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3));
const RECOVER: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::ReturnGraveyardToHand { kinds: 2 },
    players: PlayerSet::Controller,
    filter: SacrificeFilter {
        kinds: 2,
        keywords: Keywords::NONE,
        source_only: false,
        nonland: false,
        other: false,
        tokens: None,
        subtype: None,
        artifact_enchantment_or_token: false,
    },
    amount: 1,
    optional_skip: None,
};
const WEAKEN: Instruction = Instruction::Grow {
    subject: Subject::Targets,
    power: -3,
    toughness: -1,
};
const DRAIN: Instruction = Instruction::LoseLife(PlayerSet::Targeted, 2);
const GAIN: Instruction = Instruction::GainLife(PlayerSet::Controller, 2);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Mill and recover a land and destroy a small noncreature permanent",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TARGETS[0]),
                TargetSpec::one(TARGETS[1]),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                MILL,
                RECOVER,
                Instruction::SelectGroup(1),
                Instruction::Destroy,
            ],
        },
        SpellMode {
            text: "Mill and recover a land and weaken a creature",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TARGETS[0]),
                TargetSpec::one(TARGETS[2]),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                MILL,
                RECOVER,
                Instruction::SelectGroup(1),
                WEAKEN,
            ],
        },
        SpellMode {
            text: "Mill and recover a land and drain an opponent",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TARGETS[0]),
                TargetSpec::one(TARGETS[3]),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                MILL,
                RECOVER,
                Instruction::SelectGroup(1),
                DRAIN,
                GAIN,
            ],
        },
        SpellMode {
            text: "Destroy a small noncreature permanent and weaken a creature",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TARGETS[1]),
                TargetSpec::one(TARGETS[2]),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::Destroy,
                Instruction::SelectGroup(1),
                WEAKEN,
            ],
        },
        SpellMode {
            text: "Destroy a small noncreature permanent and drain an opponent",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TARGETS[1]),
                TargetSpec::one(TARGETS[3]),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                Instruction::Destroy,
                Instruction::SelectGroup(1),
                DRAIN,
                GAIN,
            ],
        },
        SpellMode {
            text: "Weaken a creature and drain an opponent",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TARGETS[2]),
                TargetSpec::one(TARGETS[3]),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                WEAKEN,
                Instruction::SelectGroup(1),
                DRAIN,
                GAIN,
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
