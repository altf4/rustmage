pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::graveyard(0, TargetRelation::Opponent)),
        program: &[Instruction::EXILE],
    }],
    ..CardRules::EMPTY
};
