// Creature-or-Vehicle legality and attachment bonuses share the frozen layered query.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 3,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(1, 2),
        StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CreatureOrVehicle(CastRelation::Any))),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLASH,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Untap(Subject::Attached)],
    }],
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Vehicle"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
