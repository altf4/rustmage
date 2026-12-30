pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::MinusOne,
            1,
        )],
    }],
    extras: &CardExtras {
        phyrexian_spell_symbol: Some(ChoiceColor::Black),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
