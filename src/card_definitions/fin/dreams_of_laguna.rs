pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::surveil(1), Instruction::draw(1)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
