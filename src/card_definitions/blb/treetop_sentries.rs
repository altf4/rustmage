pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::Forage { skip: 1 },
        Instruction::draw(1),
    ])],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
