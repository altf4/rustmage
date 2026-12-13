pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DamagePlayers(PlayerSet::Opponent, 3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileSourceAndNamed {
                    name: "Dragon's Approach",
                    amount: 4,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 4,
                optional_skip: Some(1),
            },
            Instruction::Search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Creature,
                    SearchFilter::Subtype("Dragon"),
                ]),
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            }),
        ],
    ),
    deck_limit: None,
    ..CardRules::EMPTY
};
