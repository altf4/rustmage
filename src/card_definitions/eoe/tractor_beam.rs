pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Union(&[
        TargetRule::CREATURE,
        TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Spacecraft"),
        },
    ]))),
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Spacecraft"),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Tap(Subject::Attached)],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Control,
            fragments: &[StaticAbilityFragment::ControlAttached],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedUntap(
                UntapRestriction::ControllerStep,
            )],
        },
    ],
    ..CardRules::EMPTY
};
