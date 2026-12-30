pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::mill(PlayerSet::Controller, 3),
        Instruction::gain_life(3),
    ])],
    ..CardRules::EMPTY
};
