pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEntersYou,
        targets: one(TargetRule::Any),
        program: &[Instruction::EventObjectPowerDamage],
    }],
    ..CardRules::EMPTY
};
