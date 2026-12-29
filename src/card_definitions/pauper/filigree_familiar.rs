pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::gain_life(2)]),
        TriggeredAbility::dies(&[Instruction::draw(1)]),
    ],
    ..CardRules::EMPTY
};
