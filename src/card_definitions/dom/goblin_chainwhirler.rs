pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            &[BattlefieldFilter {
                kinds: 1 | PLANESWALKER_KIND,
                ..BattlefieldFilter::OPPONENTS
            }],
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: Some(PlayerSet::Opponent),
                target_amount: 0,
            },
        )],
    }],
    ..CardRules::EMPTY
};
