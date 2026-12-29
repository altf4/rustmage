pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor,
    )])],
    ..CardRules::EMPTY
};
