pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardCards(2),
                filter: SacrificeFilter::ANY,
            }),
            exile_self: true,
            ..ActivationCost::TAP
        },
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutColors(colors::BLACK),
        }),
        &[Instruction::DESTROY_WITHOUT_REGENERATION],
    )],
    ..CardRules::EMPTY
};
