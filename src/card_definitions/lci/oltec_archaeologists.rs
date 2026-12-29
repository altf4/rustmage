pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Return target artifact card from your graveyard to your hand.",
            targets: one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode::untargeted("Scry 3.", &[Instruction::scry(3)]),
    ])])],
    ..CardRules::EMPTY
};
