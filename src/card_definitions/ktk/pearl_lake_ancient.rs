pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 7),
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::PROWESS],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnLands(3),
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    ..CardRules::EMPTY
};
