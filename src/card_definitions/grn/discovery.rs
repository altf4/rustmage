pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::surveil(2), Instruction::draw(1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11516)),
        cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
            ManaCost::with_symbols(1, &[ChoiceColor::Black]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
