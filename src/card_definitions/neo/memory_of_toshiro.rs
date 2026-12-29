pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Black, 1),
            quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
        })],
    )],
    ..CardRules::EMPTY
};
