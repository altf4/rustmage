pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnToHand,
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::LAND),
        &[Instruction::SetTargetBasicLandTypeUntilCleanup],
    )],
    ..CardRules::EMPTY
};
