// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice(SacrificeFilter::ARTIFACT, 2),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
        ],
    }],
    ..CardRules::EMPTY
};
