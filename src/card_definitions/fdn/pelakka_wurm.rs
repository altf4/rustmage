pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::gain_life(7)]),
        TriggeredAbility::dies(&[Instruction::draw(1)]),
    ],
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
