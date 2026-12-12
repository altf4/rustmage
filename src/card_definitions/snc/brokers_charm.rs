const MODES: &[SpellMode] = &[
    SpellMode {
        text: "A creature you control gets +1/+0 and deals damage equal to its power",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        program: &[
            Instruction::GrowTargetGroup {
                group: 0,
                power: 1,
                toughness: 0,
            },
            Instruction::CreaturePowerDamageAny {
                source: 0,
                recipient: 1,
            },
        ],
    },
    SpellMode {
        text: "Destroy target enchantment",
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 32,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::Destroy],
    },
    SpellMode {
        text: "Draw two cards",
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 2)],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::Modal(MODES)]),
    ..CardRules::EMPTY
};
