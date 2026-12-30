pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(2),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::TAP
        },
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    )],
    ..CardRules::EMPTY
};
