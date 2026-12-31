const ZOMBIE_HORROR: Card = Card::from_catalogue_id(19040);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardRange { minimum: 1 },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        &[Instruction::CreateTappedSizedToken {
            token: ZOMBIE_HORROR,
            size: AmountValue::Multiple {
                value: &AmountValue::PaidAdditionalCostCount,
                factor: 2,
            },
        }],
    )],
    ..CardRules::EMPTY
};
