pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModifyPlayerCreatures {
            players: PlayerSet::Controller,
            power: 1,
            toughness: 1,
            keywords: Keywords::NONE,
        }],
    }],
    ..CardRules::EMPTY
};
