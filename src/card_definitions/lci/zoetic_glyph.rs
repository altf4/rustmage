const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Type,
    fragments: &[StaticAbilityFragment::AttachedCharacteristics(
        &AttachedCharacteristics {
            name: None,
            form: PermanentForm::AddCreature,
            creature_types: &["Golem"],
            colors: &[],
            base: Some((5, 4)),
        },
    )],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT)),
    aura: Some(AuraSpec {
        kinds: ARTIFACT_KIND,
        relation: CastRelation::Any,
    }),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discover(AmountValue::Fixed(3))],
    }],
    ..CardRules::EMPTY
};
