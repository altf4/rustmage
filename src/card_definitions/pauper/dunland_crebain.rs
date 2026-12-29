pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ensure_army(Card(15270)),
        Instruction::amass(&["Orc"], 2),
    ])],
    ..CardRules::EMPTY
};
