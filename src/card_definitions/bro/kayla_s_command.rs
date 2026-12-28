pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a Construct and Strengthen a creature",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokens {
                    token: Card(6970),
                    amount: 1,
                    tapped: false,
                },
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberPermanents {
                        require_battlefield_source: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 1,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                Instruction::GrantRememberedCreatures(Keywords::DOUBLE_STRIKE),
            ],
        },
        SpellMode {
            text: "Create a Construct and Find a basic Plains",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokens {
                    token: Card(6970),
                    amount: 1,
                    tapped: false,
                },
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Plains"),
                    ]),
                    1,
                )),
            ],
        },
        SpellMode {
            text: "Create a Construct and Gain life and scry",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokens {
                    token: Card(6970),
                    amount: 1,
                    tapped: false,
                },
                Instruction::GainLife(PlayerSet::Controller, 2),
                Instruction::Scry(2),
            ],
        },
        SpellMode {
            text: "Strengthen a creature and Find a basic Plains",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberPermanents {
                        require_battlefield_source: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 1,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                Instruction::GrantRememberedCreatures(Keywords::DOUBLE_STRIKE),
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Plains"),
                    ]),
                    1,
                )),
            ],
        },
        SpellMode {
            text: "Strengthen a creature and Gain life and scry",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberPermanents {
                        require_battlefield_source: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 1,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                Instruction::GrantRememberedCreatures(Keywords::DOUBLE_STRIKE),
                Instruction::GainLife(PlayerSet::Controller, 2),
                Instruction::Scry(2),
            ],
        },
        SpellMode {
            text: "Find a basic Plains and Gain life and scry",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Plains"),
                    ]),
                    1,
                )),
                Instruction::GainLife(PlayerSet::Controller, 2),
                Instruction::Scry(2),
            ],
        },
    ]),
    mode_counts: Some(&[2, 2, 2, 2, 2, 2]),
    ..CardRules::EMPTY
};
