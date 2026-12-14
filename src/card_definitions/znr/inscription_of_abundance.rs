const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Creature);
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: false,
});
const FIGHTER: TargetSpec = TargetSpec::one(TargetRule::creature_you_control());
const OPPONENT_CREATURE: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});

const COUNTERS: Instruction = Instruction::PutCountersOnTargetGroup {
    group: 0,
    kind: CounterKind::PlusOne,
    amount: 2,
};
const LIFE: Instruction = Instruction::GainLifeScaled(
    PlayerSet::Targeted,
    AmountValue::TargetPlayerGreatestCreaturePower,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "No modes",
            targets: TargetPlan::NONE,
            program: &[],
        },
        SpellMode {
            text: "Two counters",
            targets: TargetPlan::Single(CREATURE),
            program: &[COUNTERS],
        },
        SpellMode {
            text: "Life from greatest creature power",
            targets: TargetPlan::Single(PLAYER),
            program: &[LIFE],
        },
        SpellMode {
            text: "Counters and life",
            targets: TargetPlan::Groups(&[CREATURE, PLAYER]),
            program: &[COUNTERS, Instruction::SelectGroup(1), LIFE],
        },
        SpellMode {
            text: "Fight",
            targets: TargetPlan::Groups(&[FIGHTER, OPPONENT_CREATURE]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
        SpellMode {
            text: "Counters and fight",
            targets: TargetPlan::Groups(&[CREATURE, FIGHTER, OPPONENT_CREATURE]),
            program: &[
                COUNTERS,
                Instruction::Fight {
                    source: 1,
                    recipient: 2,
                },
            ],
        },
        SpellMode {
            text: "Life and fight",
            targets: TargetPlan::Groups(&[PLAYER, FIGHTER, OPPONENT_CREATURE]),
            program: &[
                LIFE,
                Instruction::Fight {
                    source: 1,
                    recipient: 2,
                },
            ],
        },
        SpellMode {
            text: "Counters, life, and fight",
            targets: TargetPlan::Groups(&[CREATURE, PLAYER, FIGHTER, OPPONENT_CREATURE]),
            program: &[
                COUNTERS,
                Instruction::SelectGroup(1),
                LIFE,
                Instruction::Fight {
                    source: 2,
                    recipient: 3,
                },
            ],
        },
    ]),
    mode_counts: Some(&[0, 1, 1, 2, 1, 2, 2, 3]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 0, 1, 0],
        }),
        unkicked_mode_count: Some(1),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
