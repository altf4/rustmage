pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Create a Construct and Strengthen a creature",
            &[
                Instruction::create_tokens(Card(6970), 1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberPermanents {
                        require_battlefield_source: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::GrantRememberedCreatures(Keywords::DOUBLE_STRIKE),
            ],
        ),
        SpellMode::untargeted(
            "Create a Construct and Find a basic Plains",
            &[
                Instruction::create_tokens(Card(6970), 1),
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Plains"),
                    ]),
                    1,
                )),
            ],
        ),
        SpellMode::untargeted(
            "Create a Construct and Gain life and scry",
            &[
                Instruction::create_tokens(Card(6970), 1),
                Instruction::gain_life(2),
                Instruction::scry(2),
            ],
        ),
        SpellMode::untargeted(
            "Strengthen a creature and Find a basic Plains",
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberPermanents {
                        require_battlefield_source: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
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
        ),
        SpellMode::untargeted(
            "Strengthen a creature and Gain life and scry",
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberPermanents {
                        require_battlefield_source: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::GrantRememberedCreatures(Keywords::DOUBLE_STRIKE),
                Instruction::gain_life(2),
                Instruction::scry(2),
            ],
        ),
        SpellMode::untargeted(
            "Find a basic Plains and Gain life and scry",
            &[
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::AllOf(&[
                        SearchFilter::BasicLand,
                        SearchFilter::Subtype("Plains"),
                    ]),
                    1,
                )),
                Instruction::gain_life(2),
                Instruction::scry(2),
            ],
        ),
    ]),
    mode_counts: Some(&[2, 2, 2, 2, 2, 2]),
    ..CardRules::EMPTY
};
