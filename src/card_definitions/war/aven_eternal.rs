pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ensure_army(Card::from_catalogue_id(11159)),
        Instruction::amass(&["Zombie"], 1),
    ])],
    ..CardRules::EMPTY
};
