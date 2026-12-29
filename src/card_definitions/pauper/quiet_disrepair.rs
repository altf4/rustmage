pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_ENCHANTMENT)),
    aura: Some(AuraSpec {
        kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Destroy enchanted permanent.",
                &[Instruction::destroy_permanent(Subject::Attached)],
            ),
            SpellMode::untargeted("You gain 2 life.", &[Instruction::gain_life(2)]),
        ])],
    )],

    ..CardRules::EMPTY
};
