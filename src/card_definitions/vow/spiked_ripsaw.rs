pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedAttacks,
        &[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    subtype: Some("Forest"),
                    ..SacrificeFilter::LAND
                },
                1,
            ),
            Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
    }],
    ..CardRules::EMPTY
};
