pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::FilteredCost {
                            action: CostAction::TapPermanents(1),
                            any: &[CostMatch::Legendary],
                        },
                        filter: SacrificeFilter::CREATURE,
                    }),
                    tap: true,
                    ..ActivationCost::mana(generic(4))
                },
                &[Instruction::VentureIntoDungeon(&[
                    Card::from_catalogue_id(8693),
                    Card::from_catalogue_id(8694),
                    Card::from_catalogue_id(8695),
                ])],
            )
        },
    ],
    ..CardRules::EMPTY
};
