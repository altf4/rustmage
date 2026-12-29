// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Red, 1),
            quality: &ManaQuality::restricted(ManaRestriction::ArtifactSpellOrActivation),
        },
    )])],

    ..CardRules::EMPTY
};
