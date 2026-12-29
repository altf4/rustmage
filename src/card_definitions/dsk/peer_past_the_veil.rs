pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardHand(PlayerSet::Controller),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
