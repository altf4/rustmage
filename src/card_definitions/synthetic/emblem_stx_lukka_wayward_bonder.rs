pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_CREATURE_ENTERS,
        targets: one(TargetRule::Any),
        program: &[Instruction::DamageByObject {
            actor: DamageActor::EventPower,
            players: None,
        }],
    }],
    ..CardRules::EMPTY
};
