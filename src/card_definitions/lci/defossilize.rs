pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1)),
        &[Instruction::ReturnToBattlefieldThenExplore(
            AmountValue::Fixed(2),
        )],
    ),
    ..CardRules::EMPTY
};
