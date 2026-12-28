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
                Instruction::PutCreatureCounters {
                    creatures: CreatureSet::YOURS,
                    kind: CounterKind::PlusOne,
                    amount: 2,
                    remember: false,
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
                Instruction::PutCreatureCounters {
                    creatures: CreatureSet::YOURS,
                    kind: CounterKind::PlusOne,
                    amount: 2,
                    remember: false,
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
                Instruction::PutCreatureCounters {
                    creatures: CreatureSet::YOURS,
                    kind: CounterKind::PlusOne,
                    amount: 2,
                    remember: false,
                },
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
