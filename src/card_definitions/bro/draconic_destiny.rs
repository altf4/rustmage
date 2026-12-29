// Direct typed port. All fragments are one printed effect beginning in layer four.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        &[Instruction::ReturnSourceFromFirstPublicZoneToHand],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Dragon"),
            StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            },
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING.union(Keywords::HASTE)),
        ],
    }],
    ..CardRules::EMPTY
};
