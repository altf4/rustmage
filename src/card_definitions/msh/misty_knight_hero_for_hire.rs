pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(generic(2))
        },
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::CardsDiscardedThisTurn),
        )],
    )],
    ..CardRules::EMPTY
};
