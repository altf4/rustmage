const ARTIFACT_OR_ENCHANTMENT: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 16 | 32,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
const GRAVEYARD_OWNER: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: false,
});
const EXILE_GRAVEYARD: Instruction = Instruction::ExileGraveyard(PlayerSet::Targeted);
const GAIN_LIFE: Instruction = Instruction::GainLife(PlayerSet::Controller, 4);

const MODES: &[SpellMode] = &[
    SpellMode {
        text: "Choose no modes",
        targets: TargetPlan::NONE,
        program: &[],
    },
    SpellMode {
        text: "Destroy an artifact or enchantment",
        targets: TargetPlan::Single(ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::Destroy],
    },
    SpellMode {
        text: "Exile a player's graveyard",
        targets: TargetPlan::Single(GRAVEYARD_OWNER),
        program: &[EXILE_GRAVEYARD],
    },
    SpellMode {
        text: "Destroy an artifact or enchantment and exile a player's graveyard",
        targets: TargetPlan::Groups(&[ARTIFACT_OR_ENCHANTMENT, GRAVEYARD_OWNER]),
        program: &[
            Instruction::Destroy,
            Instruction::SelectGroup(1),
            EXILE_GRAVEYARD,
        ],
    },
    SpellMode {
        text: "Gain 4 life",
        targets: TargetPlan::NONE,
        program: &[GAIN_LIFE],
    },
    SpellMode {
        text: "Destroy an artifact or enchantment and gain 4 life",
        targets: TargetPlan::Single(ARTIFACT_OR_ENCHANTMENT),
        program: &[Instruction::Destroy, GAIN_LIFE],
    },
    SpellMode {
        text: "Exile a player's graveyard and gain 4 life",
        targets: TargetPlan::Single(GRAVEYARD_OWNER),
        program: &[EXILE_GRAVEYARD, GAIN_LIFE],
    },
    SpellMode {
        text: "Destroy an artifact or enchantment, exile a player's graveyard, and gain 4 life",
        targets: TargetPlan::Groups(&[ARTIFACT_OR_ENCHANTMENT, GRAVEYARD_OWNER]),
        program: &[
            Instruction::Destroy,
            Instruction::SelectGroup(1),
            EXILE_GRAVEYARD,
            GAIN_LIFE,
        ],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayColoredUnitsReflexive {
                ability: 1,
                color: ChoiceColor::Green,
                maximum: 3,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ModalUpToX {
                modes: MODES,
                counts: &[0, 1, 1, 2, 1, 2, 2, 3],
            }],
        },
    ],
    ..CardRules::EMPTY
};
