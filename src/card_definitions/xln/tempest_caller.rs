pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::affect_group(
            BattlefieldGroup::TARGET_PLAYERS_CREATURES,
            BattlefieldGroupEffect::Tap,
        )],
    }],
    ..CardRules::EMPTY
};
