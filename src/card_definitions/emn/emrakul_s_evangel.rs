pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::SacrificeRange { minimum: 0 },
                    any: &[CostMatch::WithoutSubtype("Eldrazi")],
                },
                filter: SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::CREATURE
                },
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(15992),
            amount: AmountValue::PaidCreatureSacrificeCount,
            tapped: false,
        }],
    )],
    ..CardRules::EMPTY
};
