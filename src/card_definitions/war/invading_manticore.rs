// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ensure_army(Card::from_catalogue_id(11159)),
        Instruction::amass(&["Zombie"], 2),
    ])],
    ..CardRules::EMPTY
};
