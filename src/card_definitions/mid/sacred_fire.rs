pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::damage(2), Instruction::gain_life(2)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            4,
            &[ChoiceColor::White, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
