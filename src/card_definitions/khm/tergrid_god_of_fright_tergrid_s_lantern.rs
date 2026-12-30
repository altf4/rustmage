pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::NontokenSacrificedOrPermanentDiscarded(CastRelation::Opponent),
        &[
            Instruction::may_if(OptionalCondition::EventCardCanReturnFromGraveyard, 1),
            Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL),
        ],
    )],
    ..CardRules::EMPTY
};
