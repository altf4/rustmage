pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::ARTIFACT_OR_ENCHANTMENT)),
    aura: Some(AuraSpec {
        kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy enchanted permanent.",
                targets: TargetPlan::NONE,
                program: &[Instruction::DestroyAttached],
            },
            SpellMode {
                text: "You gain 2 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(2)],
            },
        ])],
    }],

    ..CardRules::EMPTY
};
