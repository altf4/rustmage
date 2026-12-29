pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            filters: &[BattlefieldFilter::YOUR_CREATURE],
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::Grant(Keywords::VIGILANCE),
        }],
    }],
    ..CardRules::EMPTY
};
