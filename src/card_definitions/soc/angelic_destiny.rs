// Direct typed port. All fragments are one printed effect beginning in layer four.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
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
    ..CardRules::EMPTY
};
