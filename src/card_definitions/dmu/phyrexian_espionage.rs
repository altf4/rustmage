pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::IfKicked { skip: 1 },
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
