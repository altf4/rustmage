pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 1, 0, 0, 0, 1]),
            quality: &ManaQuality::restricted(ManaRestriction::AbilityActivation),
        },
    )])],
    ..CardRules::EMPTY
};
