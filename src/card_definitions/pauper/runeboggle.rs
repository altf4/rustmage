pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::counter_unless_pay(CounterSubject::Targets, 1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
