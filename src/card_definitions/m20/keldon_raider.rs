pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::discard_up_to_draw(1),
    ])],
    ..CardRules::EMPTY
};
