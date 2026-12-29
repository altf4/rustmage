pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(object(CREATURE_KIND | LAND_KIND)),
        program: &[Instruction::Untap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
