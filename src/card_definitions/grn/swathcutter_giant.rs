pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayerCreatures {
            players: PlayerSet::EventPlayer,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
