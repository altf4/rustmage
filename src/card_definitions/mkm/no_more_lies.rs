pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            subject: CounterSubject::Targets,
            costs: &[ResolutionCost::generic(AmountValue::Fixed(3))],
            exile: true,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
