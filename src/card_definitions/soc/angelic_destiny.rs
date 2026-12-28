// Direct typed port. All fragments are one printed effect beginning in layer four.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1))),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::ReturnSourceFromFirstPublicZoneToHand],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Angel"),
            StaticAbilityFragment::attachment_stats(4, 4),
            StaticAbilityFragment::AttachmentKeywords(
                Keywords::FLYING.union(Keywords::FIRST_STRIKE),
            ),
        ],
    }],
    extras: &CardExtras {
        attached_subtype: Some("Angel"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
