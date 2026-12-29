pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(1 | 16)),
        &[Instruction::counter_unless_pay(CounterSubject::Targets, 4)],
    ),

    ..CardRules::EMPTY
};
