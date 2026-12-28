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
        condition: TriggerCondition::FilteredEntersAny(EntryPredicate::Kinds(16)),
        targets: TargetPlan::NONE,
        program: &[Instruction::May { skip: 1 }, Instruction::UntapSource],
    }],
    ..CardRules::EMPTY
};
