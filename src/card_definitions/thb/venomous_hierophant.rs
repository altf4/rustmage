pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Controller,
        3,
    )])],
    ..CardRules::EMPTY
};
