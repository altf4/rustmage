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
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Targeted,
                    amount: AmountValue::Fixed(3),
                    result: LibraryExile::Remember,
                },
                Instruction::ChooseExileForAnyColorPlayThroughNextTurn {
                    owner: PlayerSet::Targeted,
                },
            ],
        },
    ]),

    ..CardRules::EMPTY
};
