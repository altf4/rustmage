// Complete restricted-mana behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Blue, 1),
            quality: &ManaQuality::restricted(ManaRestriction::ExceptNonArtifactSpells),
        },
    )])],
    ..CardRules::EMPTY
};
