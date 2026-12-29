pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::graveyard(0, TargetRelation::Opponent)),
        program: &[Instruction::ExileGraveTargets],
    }],
    ..CardRules::EMPTY
};
