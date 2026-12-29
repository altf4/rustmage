// Directly authored from complete pinned Oracle and XMage executable behavior.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 2),
        Instruction::draw(1),
        Instruction::cannot_be_blocked(Subject::Source),
    ])],
    ..CardRules::EMPTY
};
