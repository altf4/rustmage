pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::counter_unless_pay::<4>(CounterSubject::Targets),
            Instruction::create_tokens(Card(8111), 1),
        ],
    ),
    ..CardRules::EMPTY
};
