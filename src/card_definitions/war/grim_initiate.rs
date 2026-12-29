// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ensure_army(Card::from_catalogue_id(11159)),
        Instruction::amass(&["Zombie"], 1),
    ])],
    ..CardRules::EMPTY
};
