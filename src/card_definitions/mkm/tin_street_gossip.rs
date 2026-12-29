pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 0, 0, 1, 1, 0]),
            quality: &ManaQuality::restricted(ManaRestriction::FaceDownSpellOrTurnCreatureFaceUp),
        },
    )])],
    ..CardRules::EMPTY
};
