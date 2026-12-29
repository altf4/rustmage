pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            &[BattlefieldFilter::OPPOSING_CREATURE],
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: Some(PlayerSet::Opponent),
                target_amount: 0,
            },
        )],
    }],
    ..CardRules::EMPTY
};
