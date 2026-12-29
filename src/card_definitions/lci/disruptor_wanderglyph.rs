pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::graveyard(0, TargetRelation::Opponent)),
        program: &[Instruction::EXILE],
    }],
    ..CardRules::EMPTY
};
