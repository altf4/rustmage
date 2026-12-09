pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: generic(3),
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::TapSource,
        ],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 6,
        colored: [0, 0, 0, 2, 0, 0],
    })],
    keywords: Keywords::MENACE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::IntrinsicKeywords(Keywords::MENACE)],
    }],
    ..CardRules::EMPTY
};
