pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT)),
    aura: Some(AuraSpec {
        kinds: ARTIFACT_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedCharacteristics(
            &AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCreature,
                creature_types: &[],
                colors: &[],
                base: Some((4, 4)),
            },
        )],
    }],
    ..CardRules::EMPTY
};
