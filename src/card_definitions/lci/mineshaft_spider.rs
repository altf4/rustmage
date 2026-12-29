pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::mill(PlayerSet::Controller, 2),
    ])],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
