pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a graveyard and gain life, then Search for lands",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[
                Instruction::ExileGraveyardRememberCount(PlayerSet::Targeted),
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::MovedCount),
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::Land,
                    maximum: 2,
                    destination: SearchDestination::Battlefield,
                    tapped: true,
                    reveal: false,
                }),
            ],
        },
        SpellMode {
            text: "Exile a graveyard and gain life, then Create Bears",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[
                Instruction::ExileGraveyardRememberCount(PlayerSet::Targeted),
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::MovedCount),
                Instruction::CreateTokensFor {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5414),
                    amount: 2,
                    tapped: false,
                },
            ],
        },
        SpellMode {
            text: "Exile a graveyard and gain life, then Put counters on creatures",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[
                Instruction::ExileGraveyardRememberCount(PlayerSet::Targeted),
                Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::MovedCount),
                Instruction::PutCreatureGroupCounters {
                    filters: &[CreatureFilter {
                        relation: 0,
                        other: false,
                        subtype: None,
                        keyword: Keywords::NONE,
                        attacking: false,
                        tokens: None,
                        artifact: false,
                    }],
                    kind: CounterKind::PlusOne,
                    amount: 2,
                },
            ],
        },
        SpellMode {
            text: "Search for lands, then Create Bears",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::Land,
                    maximum: 2,
                    destination: SearchDestination::Battlefield,
                    tapped: true,
                    reveal: false,
                }),
                Instruction::CreateTokensFor {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5414),
                    amount: 2,
                    tapped: false,
                },
            ],
        },
        SpellMode {
            text: "Search for lands, then Put counters on creatures",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::Land,
                    maximum: 2,
                    destination: SearchDestination::Battlefield,
                    tapped: true,
                    reveal: false,
                }),
                Instruction::PutCreatureGroupCounters {
                    filters: &[CreatureFilter {
                        relation: 0,
                        other: false,
                        subtype: None,
                        keyword: Keywords::NONE,
                        attacking: false,
                        tokens: None,
                        artifact: false,
                    }],
                    kind: CounterKind::PlusOne,
                    amount: 2,
                },
            ],
        },
        SpellMode {
            text: "Create Bears, then Put counters on creatures",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CreateTokensFor {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5414),
                    amount: 2,
                    tapped: false,
                },
                Instruction::PutCreatureGroupCounters {
                    filters: &[CreatureFilter {
                        relation: 0,
                        other: false,
                        subtype: None,
                        keyword: Keywords::NONE,
                        attacking: false,
                        tokens: None,
                        artifact: false,
                    }],
                    kind: CounterKind::PlusOne,
                    amount: 2,
                },
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
