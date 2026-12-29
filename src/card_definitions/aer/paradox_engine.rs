pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                nonland: true,
                ..BattlefieldFilter::YOURS
            }]),
            BattlefieldGroupEffect::UNTAP,
        )],
    }],
    ..CardRules::EMPTY
};
