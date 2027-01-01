pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEnters,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::OPPOSING_CREATURES,
            predicates: &[TargetPredicate::ToughnessAtMostStat(StatValue::Count(
                CountFilter {
                    subtype: Some("Island"),
                    ..CountFilter::controlled(LAND_KIND)
                },
            ))],
            effect: BattlefieldGroupEffect::ReturnToHand,
        }],
    )],
    ..CardRules::EMPTY
};
