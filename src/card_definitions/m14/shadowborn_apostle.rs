pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    deck_limit: None,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::SacrificePermanents(6),
                    any: &[CostMatch::Name("Shadowborn Apostle")],
                },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::BLACK)
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AllOf(&[SearchFilter::Creature, SearchFilter::Subtype("Demon")]),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};
