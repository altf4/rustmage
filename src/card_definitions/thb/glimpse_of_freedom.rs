pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(1)]),
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(2, &[ChoiceColor::Blue]), 5)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
