pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw two cards and lose 2 life",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::LoseLife(PlayerSet::Controller, 2),
            ],
        },
        SpellMode {
            text: "Give opposing creatures -1/-1",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowPlayerCreatures {
                players: PlayerSet::Opponent,
                power: -1,
                toughness: -1,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
