pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::CREATURES,
            BattlefieldGroupEffect::RemoveKeywords(Keywords::FLYING),
        )],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificeSnowLand,
                    filter: SacrificeFilter::LAND,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};
