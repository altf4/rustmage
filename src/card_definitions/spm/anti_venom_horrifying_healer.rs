const PREVENT: ReplacementSpec = ReplacementSpec::PreventSelfDamageWithCounters;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCast,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    ..CardRules::EMPTY
};
