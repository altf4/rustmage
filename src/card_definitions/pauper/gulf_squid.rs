pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::affect_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::Targeted,
                kinds: LAND_KIND,
            },
            BattlefieldGroupEffect::Tap,
        )],
    }],
    ..CardRules::EMPTY
};
