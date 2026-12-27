pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowPlayerCreatures {
            players: PlayerSet::Controller,
            power: 1,
            toughness: 1,
        }],
    }],

    ..CardRules::EMPTY
};
