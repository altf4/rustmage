pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Creature),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::MinusOne,
            amount: 1,
        }],
    }],
    extras: &CardExtras {
        phyrexian_spell_symbol: Some(ChoiceColor::Black),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
