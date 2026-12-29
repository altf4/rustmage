pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Break Their Chains",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Interrogate Them",
            targets: one(TargetRule::OPPONENT),
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Targeted,
                    amount: AmountValue::Fixed(3),
                },
                Instruction::ChooseExileForAnyColorPlayThroughNextTurn {
                    owner: PlayerSet::Targeted,
                },
            ],
        },
    ]),

    ..CardRules::EMPTY
};
