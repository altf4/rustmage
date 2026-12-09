const COUNTER_TARGET: TargetPlan = one(TargetRule::Spell);
const DRAW_DISCARD: &[Instruction] = &[
    Instruction::Draw(PlayerSet::Controller, 2),
    Instruction::Discard(PlayerSet::Controller, 1),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter a spell",
            targets: COUNTER_TARGET,
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Draw two and discard one",
            targets: TargetPlan::NONE,
            program: DRAW_DISCARD,
        },
        SpellMode {
            text: "Counter a spell, then draw two and discard one",
            targets: COUNTER_TARGET,
            program: &[
                Instruction::Counter,
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::Discard(PlayerSet::Controller, 1),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
