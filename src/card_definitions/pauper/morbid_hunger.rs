pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::damage(3), Instruction::gain_life(3)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(7, &[ChoiceColor::Black; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
