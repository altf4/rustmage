pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ensure_army(Card(15270)),
        Instruction::amass(&["Orc"], 1),
    ])],
    ..CardRules::EMPTY
};
