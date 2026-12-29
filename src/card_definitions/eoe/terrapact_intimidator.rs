// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::may_for(PlayerSet::Targeted, 2),
            Instruction::create_tokens(Card(5238), 2),
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        ],
    }],
    ..CardRules::EMPTY
};
