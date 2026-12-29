// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::OPPOSING_CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND,
        relation: CastRelation::Opponent,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Tap(Subject::Attached),
            Instruction::RemoveAllCountersFrom(Subject::Attached),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Text,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: Some("Humble Merchant"),
                form: PermanentForm::Preserve,
                creature_types: &["Citizen"],
                colors: &[],
                base: Some((1, 1)),
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::attached_mana(
                CREATURE_KIND,
                ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
