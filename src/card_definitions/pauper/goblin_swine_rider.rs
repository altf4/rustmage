pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesBlocked,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::CREATURE],
            predicates: &[TargetPredicate::AttackingOrBlocking],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(2),
                players: None,
                target_amount: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};
