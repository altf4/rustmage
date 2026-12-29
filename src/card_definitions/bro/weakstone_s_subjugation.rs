pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(object(1 | 16))),
    aura: Some(AuraSpec {
        kinds: 17,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 3,
                    colored: [0, 0, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::Tap(Subject::Attached),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    ..CardRules::EMPTY
};
