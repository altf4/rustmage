pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),

    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventTargetControllerUntapWhileSourceControlled,
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellsTargetingSourceGenericCost(2)],
    }],
    ..CardRules::EMPTY
};
