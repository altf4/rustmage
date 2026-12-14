pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[Instruction::PutCountersScaled {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Stat(StatValue::PartySize),
        }],
    ),
    ..CardRules::EMPTY
};
