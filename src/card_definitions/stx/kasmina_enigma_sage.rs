pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantOtherPlaneswalkersSourceLoyaltyAbilities],
    }],
    activated: &[
        ActivatedAbility::loyalty(2, TargetPlan::NONE, &[Instruction::scry(1)]),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::CreateTokensThenCounters {
                    token: Card::from_catalogue_id(5347),
                    amount: 1,
                    kind: CounterKind::PlusOne,
                    counters: AmountValue::ChosenX,
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::CaptureSearchResult,
                Instruction::SearchSharingSourceColor {
                    kinds: INSTANT_OR_SORCERY,
                    destination: SearchDestination::Exile,
                },
                Instruction::CastExiledSearchResultFreeUpTo(u64::MAX),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
