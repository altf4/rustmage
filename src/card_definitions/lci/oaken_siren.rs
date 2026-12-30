// Direct typed behavior from the paired Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Blue, 1),
            quality: &ManaQuality::restricted(ManaRestriction::ArtifactSpellOrArtifactActivation),
        },
    )])],
    ..CardRules::EMPTY
};
