pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::SacrificeNonlandsExceptTypeChoices {
            by_controller: false,
        },
    ])],
    ..CardRules::EMPTY
};
