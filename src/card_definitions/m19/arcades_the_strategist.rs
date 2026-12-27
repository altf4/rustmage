pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureWithKeyword(
            Keywords::DEFENDER,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ControlledCombatDamageByToughnessWithKeyword(Keywords::DEFENDER),
            StaticAbilityFragment::ControlledAttackWithoutDefender,
        ],
    }],
    ..CardRules::EMPTY
};
