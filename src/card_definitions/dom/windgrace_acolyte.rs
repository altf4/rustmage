pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 3),
        Instruction::gain_life(3),
    ])],
    ..CardRules::EMPTY
};
