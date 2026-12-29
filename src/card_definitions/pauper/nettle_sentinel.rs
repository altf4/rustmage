pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: 16,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::may(1), Instruction::Untap(Subject::Source)],
    }],
    ..CardRules::EMPTY
};
