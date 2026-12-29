// Direct typed implementation: Oracle includes every other Hero permanent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING.union(Keywords::FIRST_STRIKE),
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility::attacks(&[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Hero"),
                ..BattlefieldFilter::YOURS
            }]),
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::SourceToughness,
                keywords: Keywords::NONE,
            },
        }]),
    ],
    ..CardRules::EMPTY
};
