pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureTargetedBySpell,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::AddPoison(PlayerSet::Targeted, 1)],
    }],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
