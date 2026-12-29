pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::discard_hand(PlayerSet::Controller),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::CardsDiscardedThisTurn),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
