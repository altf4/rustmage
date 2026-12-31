pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::AtStep {
                step: TriggerStep::Draw,
                relation: CastRelation::You,
            },
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[Instruction::discard_hand(PlayerSet::Controller)],
        ),
    ],
    ..CardRules::EMPTY
};
