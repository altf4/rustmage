const fn loyalty(amount: i32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        loyalty(
            2,
            &[
                Instruction::MaySacrificeForManaValue {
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
                    skip: 1,
                },
                Instruction::SearchSacrificedManaValue {
                    kinds: 1,
                    increment: 1,
                },
            ],
        ),
        loyalty(
            1,
            &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(5)),
                Instruction::SelectMilled(MilledSelectionSpec {
                    filter: MilledFilter::Kinds(1),
                    count: MilledCount::Range {
                        minimum: 0,
                        maximum: 5,
                    },
                    destination: MilledDestination::Hand,
                }),
            ],
        ),
        loyalty(
            -1,
            &[Instruction::CreateTokens {
                token: Card(7239),
                amount: 1,
                tapped: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
