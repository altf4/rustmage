const fn loyalty(cost: i32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: true,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            loyalty: Some(cost),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantOtherPlaneswalkersSourceLoyaltyAbilities],
    }],
    activated: &[
        loyalty(2, &[Instruction::scry(1)]),
        loyalty(
            0,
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
        loyalty(
            -8,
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
