// Exact post-mill recovery and a land-discard activation; no wording evaluation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Black, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 4),
        Instruction::SelectMilled(MilledSelectionSpec {
            filter: MilledFilter::Kinds(CREATURE_KIND | LAND_KIND),
            count: MilledCount::Range {
                minimum: 0,
                maximum: 1,
            },
            destination: MilledDestination::LibraryTop,
        }),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black, ChoiceColor::Green, ChoiceColor::Green],
                ),
                ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black, ChoiceColor::Black, ChoiceColor::Green],
                ),
                ManaCost::with_symbols(2, &[ChoiceColor::Black; 3]),
            ],
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::LAND,
            }),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green; 3]))
        },
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5501),
            amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(LAND_KIND))),
            tapped: false,
        }],
    )],
    ..CardRules::EMPTY
};
