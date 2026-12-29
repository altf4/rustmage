pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::PutDepartedSourceNthFromTop(1),
    ])],
    ..CardRules::EMPTY
};
