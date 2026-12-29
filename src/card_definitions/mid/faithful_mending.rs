pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::gain_life(2),
            Instruction::draw(2),
            Instruction::discard(2),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
