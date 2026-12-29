pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(1, &[ChoiceColor::Blue]),
            skip: 1,
        },
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
