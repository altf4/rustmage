pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ChooseNamedOutsideGameCard("Legion Angel"),
    ])],
    ..CardRules::EMPTY
};
