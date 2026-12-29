pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::YOURS],
            predicates: &[TargetPredicate::Snow],
            effect: BattlefieldGroupEffect::UNTAP,
        }],
    }],
    ..CardRules::EMPTY
};
