pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create a Construct and Strengthen a creature",
            targets: TargetPlan::NONE,
            program: &[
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
        },
        SpellMode {
            text: "Create a Construct and Find a basic Plains",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tokens(Card(6970), 1),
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
                Instruction::create_tokens(Card(6970), 1),
                Instruction::gain_life(2),
                Instruction::scry(2),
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
                Instruction::gain_life(2),
                Instruction::scry(2),
            ],
        },
    ]),
    mode_counts: Some(&[2, 2, 2, 2, 2, 2]),
    ..CardRules::EMPTY
};
