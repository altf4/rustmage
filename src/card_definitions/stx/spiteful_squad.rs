pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::DEATHTOUCH,
    enters: Counters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::PutSourceCountersOnTargets],
    }],
    ..CardRules::EMPTY
};
