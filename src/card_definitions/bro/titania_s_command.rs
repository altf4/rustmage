pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile a graveyard and gain life, then Search for lands",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[
                Instruction::ExileGraveyardRememberCount(PlayerSet::Targeted),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
                Instruction::search(SearchSpec::to_battlefield(SearchFilter::Land, 2, true)),
            ],
        },
        SpellMode {
            text: "Exile a graveyard and gain life, then Create Bears",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[
                Instruction::ExileGraveyardRememberCount(PlayerSet::Targeted),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
                Instruction::create_tokens(Card::from_catalogue_id(5414), 2),
            ],
        },
        SpellMode {
            text: "Exile a graveyard and gain life, then Put counters on creatures",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[
                Instruction::ExileGraveyardRememberCount(PlayerSet::Targeted),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
                Instruction::put_group_counters(
                    BattlefieldGroup::YOUR_CREATURES,
                    CounterKind::PlusOne,
                    2,
                ),
            ],
        },
        SpellMode {
            text: "Search for lands, then Create Bears",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::search(SearchSpec::to_battlefield(SearchFilter::Land, 2, true)),
                Instruction::create_tokens(Card::from_catalogue_id(5414), 2),
            ],
        },
        SpellMode {
            text: "Search for lands, then Put counters on creatures",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::search(SearchSpec::to_battlefield(SearchFilter::Land, 2, true)),
                Instruction::put_group_counters(
                    BattlefieldGroup::YOUR_CREATURES,
                    CounterKind::PlusOne,
                    2,
                ),
            ],
        },
        SpellMode {
            text: "Create Bears, then Put counters on creatures",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tokens(Card::from_catalogue_id(5414), 2),
                Instruction::put_group_counters(
                    BattlefieldGroup::YOUR_CREATURES,
                    CounterKind::PlusOne,
                    2,
                ),
            ],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
