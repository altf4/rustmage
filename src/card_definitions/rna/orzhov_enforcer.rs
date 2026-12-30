// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        Card::from_catalogue_id(5477),
        1,
    )])],
    ..CardRules::EMPTY
};
