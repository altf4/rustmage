pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageBattlefieldAndTargets {
            filters: &[BattlefieldFilter {
                kinds: 1 | PLANESWALKER_KIND,
                relation: 1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            players: Some(PlayerSet::Opponent),
            amount: 1,
            target_amount: 0,
        }],
    }],
    ..CardRules::EMPTY
};
