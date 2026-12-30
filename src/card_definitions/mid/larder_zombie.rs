pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::TapPermanents(3),
                    any: &[CostMatch::Kinds(CREATURE_KIND)],
                },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::surveil(1)],
    )],
    ..CardRules::EMPTY
};
