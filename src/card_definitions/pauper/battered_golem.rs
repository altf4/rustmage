pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Enters {
            relation: CastRelation::Any,
            other: false,
            predicate: EntryPredicate::kinds(ARTIFACT_KIND),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::may(1), Instruction::Untap(Subject::Source)],
    }],
    ..CardRules::EMPTY
};
