pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardHand(PlayerSet::Controller),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::CardsDiscardedThisTurn),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
