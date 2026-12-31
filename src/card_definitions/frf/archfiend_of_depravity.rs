pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Opponent,
        },
        &[Instruction::SacrificeCreaturesExceptUpTo {
            players: PlayerSet::Opponent,
            maximum: 2,
        }],
    )],
    ..CardRules::EMPTY
};
