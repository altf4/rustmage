pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(
                Keywords::DEFENDER,
            )),
        )],
    )],
    ..CardRules::EMPTY
};
