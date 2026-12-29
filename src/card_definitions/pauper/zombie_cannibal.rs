pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::graveyard(0, TargetRelation::DamagedPlayer)),
        program: &[Instruction::may(1), Instruction::EXILE],
    }],
    ..CardRules::EMPTY
};
