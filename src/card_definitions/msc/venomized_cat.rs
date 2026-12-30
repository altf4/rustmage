pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Controller,
        2,
    )])],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
