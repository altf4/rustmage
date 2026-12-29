pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::Union(&[object(0), TargetRule::PLAYER])),
        program: &[Instruction::AddOneCounterOfEachKindToTarget],
    }],
    ..CardRules::EMPTY
};
