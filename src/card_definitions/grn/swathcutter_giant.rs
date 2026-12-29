pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::EventPlayer,
                kinds: CREATURE_KIND,
            },
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
