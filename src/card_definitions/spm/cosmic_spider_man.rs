const POWERS: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::TRAMPLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::HASTE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: POWERS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Spider"),
                ..BattlefieldFilter::YOURS
            }]),
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::Grant(POWERS),
        }],
    }],
    ..CardRules::EMPTY
};
