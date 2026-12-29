const TARGETS: [TargetRule; 4] = [
    TargetRule::PLAYER,
    TargetRule::Filtered {
        base: &TargetRule::Object(ObjectTarget {
            nonland: true,
            max_mana: 2,
            ..ObjectTarget::ANY
        }),
        predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
    },
    TargetRule::CREATURE,
    TargetRule::OPPONENT,
];
const MILL: Instruction = Instruction::mill(PlayerSet::Targeted, 3);
const RECOVER: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::ReturnGraveyardToHand { kinds: LAND_KIND },
    players: PlayerSet::Controller,
    filter: SacrificeFilter::LAND,
    amount: AmountValue::Fixed(1),
    optional_skip: None,
};
const WEAKEN: Instruction = Instruction::grow(Subject::Targets, -3, -1);
const DRAIN: Instruction = Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2));
const GAIN: Instruction = Instruction::gain_life(2);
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
                Instruction::DESTROY,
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
                Instruction::DESTROY,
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
                Instruction::DESTROY,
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
