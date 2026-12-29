pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 1),
            Instruction::TriggerWhenTargetDiesThisTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::AddPoison(PlayerSet::EventPlayer, 1)],
    )],
    ..CardRules::EMPTY
};
