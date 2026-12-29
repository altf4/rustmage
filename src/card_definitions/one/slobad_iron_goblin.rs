pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::SacrificeManaValue(ChoiceColor::Red),
            quality: &ManaQuality::restricted(
                ManaRestriction::ArtifactSpellOrBattlefieldArtifactActivation,
            ),
        })],
    )],
    ..CardRules::EMPTY
};
