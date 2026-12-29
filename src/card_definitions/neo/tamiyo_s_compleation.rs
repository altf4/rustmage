pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(
        CREATURE_KIND | ARTIFACT_KIND | PLANESWALKER_KIND,
    ))),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND | ARTIFACT_KIND | PLANESWALKER_KIND,
        relation: CastRelation::Any,
    }),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachedUntap(UntapRestriction::ControllerStep),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Tap(Subject::Attached),
            Instruction::UnattachEnchantedEquipment,
        ],
    }],
    ..CardRules::EMPTY
};
