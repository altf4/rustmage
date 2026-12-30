// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_discard(1, 1),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
    ])],
    extras: &CardExtras {
        mayhem_cost: Some(ManaCost::BLACK),
        mayhem_cost_alternatives: &[ManaCost::RED],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
