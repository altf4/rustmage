// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::lose_life(1),
    ])],
    ..CardRules::EMPTY
};
