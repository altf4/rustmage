const MODES: &[SpellMode] = &[
    SpellMode {
        text: "A creature you control gets +1/+0 and deals damage equal to its power",
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::opposing_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
        ]),
        program: &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::power_damage(&[0], 1),
        ],
    },
    SpellMode {
        text: "Destroy target enchantment",
        targets: one(TargetRule::ENCHANTMENT),
        program: &[Instruction::DESTROY],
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
