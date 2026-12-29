// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::RIOT,
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::discard_up_to_draw(1),
    ])],
    ..CardRules::EMPTY
};
