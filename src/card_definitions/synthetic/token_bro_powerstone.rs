pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colorless(1),
            quality: &ManaQuality::restricted(ManaRestriction::ExceptNonArtifactSpells),
        },
    )])],
    ..CardRules::EMPTY
};
