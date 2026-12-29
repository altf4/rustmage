pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND | PLANESWALKER_KIND)),
        &[Instruction::CounterUnlessPay {
            subject: CounterSubject::Targets,
            costs: &[ResolutionCost::generic(AmountValue::Fixed(3))],
            exile: true,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
