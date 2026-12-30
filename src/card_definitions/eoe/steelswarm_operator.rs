pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Blue, 1),
            quality: &ManaQuality::restricted(ManaRestriction::ArtifactSpell),
        })]),
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Blue, 2),
            quality: &ManaQuality::restricted(ManaRestriction::ArtifactActivation),
        })]),
    ],
    ..CardRules::EMPTY
};
