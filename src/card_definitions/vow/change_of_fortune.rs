pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardHand(PlayerSet::Controller),
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::CardsDiscardedThisTurn),
        ],
    ),
    ..CardRules::EMPTY
};
