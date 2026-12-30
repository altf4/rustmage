// Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::YOUR_UPKEEP, &[Instruction::surveil(1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::CardsLeaveGraveyard(0)),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
