const SPIRIT: Instruction = Instruction::CreateTokens {
    token: Card::from_catalogue_id(5472),
    amount: 1,
    tapped: false,
};
const RALLY: Instruction = Instruction::ModifyPlayerCreatures {
    players: PlayerSet::Controller,
    power: 1,
    toughness: 0,
    keywords: Keywords::INDESTRUCTIBLE.union(Keywords::HASTE),
};
const TWO_TARGETS: TargetPlan = TargetPlan::Groups(&[
    TargetSpec::one(TargetRule::Any),
    TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }),
]);
const DAMAGE: Instruction = Instruction::Damage(3);
const LIFE: Instruction = Instruction::GainLife(PlayerSet::Targeted, 3);
const SACRIFICE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::Sacrifice,
    players: PlayerSet::Controller,
    filter: SacrificeFilter {
        kinds: 0,
        nonland: false,
        other: false,
        source_only: false,
        artifact_enchantment_or_token: false,
        tokens: None,
        subtype: None,
        keywords: Keywords::NONE,
    },
    amount: 1,
    optional_skip: None,
};
const DRAW: Instruction = Instruction::Draw(PlayerSet::Controller, 2);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a Spirit and strengthen your creatures",
            targets: TargetPlan::NONE,
            program: &[SPIRIT, RALLY],
        },
        SpellMode {
            text: "Create a Spirit, deal damage and grant life",
            targets: TWO_TARGETS,
            program: &[
                SPIRIT,
                Instruction::SelectGroup(0),
                DAMAGE,
                Instruction::SelectGroup(1),
                LIFE,
            ],
        },
        SpellMode {
            text: "Create a Spirit, sacrifice and draw",
            targets: TargetPlan::NONE,
            program: &[SPIRIT, SACRIFICE, DRAW],
        },
        SpellMode {
            text: "Strengthen your creatures, deal damage and grant life",
            targets: TWO_TARGETS,
            program: &[
                RALLY,
                Instruction::SelectGroup(0),
                DAMAGE,
                Instruction::SelectGroup(1),
                LIFE,
            ],
        },
        SpellMode {
            text: "Strengthen your creatures, sacrifice and draw",
            targets: TargetPlan::NONE,
            program: &[RALLY, SACRIFICE, DRAW],
        },
        SpellMode {
            text: "Deal damage, grant life, sacrifice and draw",
            targets: TWO_TARGETS,
            program: &[
                Instruction::SelectGroup(0),
                DAMAGE,
                Instruction::SelectGroup(1),
                LIFE,
                SACRIFICE,
                DRAW,
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
