pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ensure_army(Card::GoblinArmyToken),
        Instruction::amass(&["Goblin"], 1),
    ])],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
