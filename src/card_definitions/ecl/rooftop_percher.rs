pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::EXILE, Instruction::gain_life(3)],
    }],
    keywords: Keywords::FLYING.union(Keywords::CHANGELING),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    ..CardRules::EMPTY
};
