// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[
            Instruction::may(2),
            Instruction::discard_hand(PlayerSet::Controller),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::SpellsCastThisTurn),
            ),
        ],
    )],
    ..CardRules::EMPTY
};
