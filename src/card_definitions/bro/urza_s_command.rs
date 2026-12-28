pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Weaken opposing creatures and Create a Powerstone",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::grow_creatures(CreatureSet::OPPONENTS, -2, 0),
                Instruction::create_tapped_tokens(Card(6972), 1),
            ],
        },
        SpellMode {
            text: "Weaken opposing creatures and Create a Construct",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::grow_creatures(CreatureSet::OPPONENTS, -2, 0),
                Instruction::create_tapped_tokens(Card(5345), 1),
            ],
        },
        SpellMode {
            text: "Weaken opposing creatures and Scry and draw",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::grow_creatures(CreatureSet::OPPONENTS, -2, 0),
                Instruction::Scry(1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
        SpellMode {
            text: "Create a Powerstone and Create a Construct",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tapped_tokens(Card(6972), 1),
                Instruction::create_tapped_tokens(Card(5345), 1),
            ],
        },
        SpellMode {
            text: "Create a Powerstone and Scry and draw",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tapped_tokens(Card(6972), 1),
                Instruction::Scry(1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
        SpellMode {
            text: "Create a Construct and Scry and draw",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tapped_tokens(Card(5345), 1),
                Instruction::Scry(1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
    ]),
    mode_counts: Some(&[2, 2, 2, 2, 2, 2]),
    ..CardRules::EMPTY
};
