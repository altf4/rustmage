pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Blue],
            ))],
            1,
        ),
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
