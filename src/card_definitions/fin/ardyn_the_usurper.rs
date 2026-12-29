pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeKeywords {
            subtype: "Demon",
            keywords: Keywords::MENACE
                .union(Keywords::LIFELINK)
                .union(Keywords::HASTE),
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::up_to(1, TargetRule::graveyard(1, TargetRelation::Any)),
        program: &[Instruction::ExileAndCopyCreatureAs {
            base: (5, 5),
            color: ChoiceColor::Black,
            subtype: "Demon",
        }],
    }],
    ..CardRules::EMPTY
};
