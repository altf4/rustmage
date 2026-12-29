// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 2),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        Instruction::scry(2),
    ])],
    ..CardRules::EMPTY
};
