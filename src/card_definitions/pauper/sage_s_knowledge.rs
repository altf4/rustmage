pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(4)),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};
