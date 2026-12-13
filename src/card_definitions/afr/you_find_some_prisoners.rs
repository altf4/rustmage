pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Break Their Chains",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Interrogate Them",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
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
