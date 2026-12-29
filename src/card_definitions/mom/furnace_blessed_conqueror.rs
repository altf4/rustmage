pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::CreateAttackingSourceCopyWithCounters(CounterKind::PlusOne),
    ])],
    ..CardRules::EMPTY
};
