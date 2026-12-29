pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::AttackingOrBlocking],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(2),
                players: GroupDamagePlayers::None,
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    )],
    ..CardRules::EMPTY
};
