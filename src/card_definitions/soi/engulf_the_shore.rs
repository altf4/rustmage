pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::ToughnessAtMostStat(StatValue::Count(
                CountFilter {
                    subtype: Some("Island"),
                    ..CountFilter::controlled(LAND_KIND)
                },
            ))],
            effect: BattlefieldGroupEffect::ReturnToHand,
        }],
    ),
    ..CardRules::EMPTY
};
