pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::gain_life(2),
        Instruction::mill(PlayerSet::Controller, 2),
    ])],
    ..CardRules::EMPTY
};
