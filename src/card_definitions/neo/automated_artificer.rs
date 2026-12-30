pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colorless(1),
            quality: &ManaQuality::restricted(ManaRestriction::ArtifactSpellOrActivation),
        },
    )])],
    ..CardRules::EMPTY
};
