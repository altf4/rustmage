pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::counter_unless_pay(CounterSubject::Targets, 4),
            Instruction::gain_life(4),
        ],
    ),
    ..CardRules::EMPTY
};
