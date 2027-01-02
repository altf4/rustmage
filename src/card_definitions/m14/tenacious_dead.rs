pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black],
            ))],
            1,
        ),
        Instruction::ReturnEventCard(ReturnSpec::OWNER.tapped()),
    ])],
    ..CardRules::EMPTY
};
