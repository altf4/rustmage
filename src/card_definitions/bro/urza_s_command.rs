pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Weaken opposing creatures and Create a Powerstone",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrowPlayerCreatures {
                    players: PlayerSet::Opponent,
                    power: -2,
                    toughness: 0,
                },
                Instruction::CreateTokens {
                    token: Card(6972),
                    amount: 1,
                    tapped: true,
                },
            ],
        },
        SpellMode {
            text: "Weaken opposing creatures and Create a Construct",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrowPlayerCreatures {
                    players: PlayerSet::Opponent,
                    power: -2,
                    toughness: 0,
                },
                Instruction::CreateTokens {
                    token: Card(5345),
                    amount: 1,
                    tapped: true,
                },
            ],
        },
        SpellMode {
            text: "Weaken opposing creatures and Scry and draw",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrowPlayerCreatures {
                    players: PlayerSet::Opponent,
                    power: -2,
                    toughness: 0,
                },
                Instruction::Scry(1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
        SpellMode {
            text: "Create a Powerstone and Create a Construct",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokens {
                    token: Card(6972),
                    amount: 1,
                    tapped: true,
                },
                Instruction::CreateTokens {
                    token: Card(5345),
                    amount: 1,
                    tapped: true,
                },
            ],
        },
        SpellMode {
            text: "Create a Powerstone and Scry and draw",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokens {
                    token: Card(6972),
                    amount: 1,
                    tapped: true,
                },
                Instruction::Scry(1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
        SpellMode {
            text: "Create a Construct and Scry and draw",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokens {
                    token: Card(5345),
                    amount: 1,
                    tapped: true,
                },
                Instruction::Scry(1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
    ]),
    mode_counts: Some(&[2, 2, 2, 2, 2, 2]),
    ..CardRules::EMPTY
};
