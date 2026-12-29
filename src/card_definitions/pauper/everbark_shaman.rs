pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter {
                    subtype: Some("Treefolk"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::TAP
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::Subtype("Forest"),
            2,
            true,
        ))],
    )],
    ..CardRules::EMPTY
};
