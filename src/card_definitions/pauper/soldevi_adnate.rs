pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[
                        CostMatch::Color(ChoiceColor::Black),
                        CostMatch::Kinds(ARTIFACT_KIND),
                    ],
                },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::SacrificeManaValue(
            ChoiceColor::Black,
        ))],
    )],
    ..CardRules::EMPTY
};
