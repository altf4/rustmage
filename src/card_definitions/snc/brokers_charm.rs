const MODES: &[SpellMode] = &[
    SpellMode {
        text: "A creature you control gets +1/+0 and deals damage equal to its power",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND)),
        ]),
        program: &[
            Instruction::GrowTargetGroup {
                group: 0,
                power: 1,
                toughness: 0,
            },
            Instruction::power_damage(&[0], 1),
        ],
    },
    SpellMode {
        text: "Destroy target enchantment",
        targets: one(object(32)),
        program: &[Instruction::Destroy],
    },
    SpellMode {
        text: "Draw two cards",
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(2)],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(MODES),
    ..CardRules::EMPTY
};
