pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::investigate(Card(5296), 1),
            Instruction::IfCastFromGraveyard { skip: 1 },
            Instruction::investigate(Card(5296), 1),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
