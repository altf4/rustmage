// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1),
        Instruction::cannot_be_blocked(Subject::Source),
    ])],
    ..CardRules::EMPTY
};
