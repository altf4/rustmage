pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
