const HEXPROOF: KeywordGrant =
    KeywordGrant::source(Keywords::HEXPROOF).when(StatValue::Count(CountFilter {
        subtype: Some("Illusion"),
        ..CountFilter::controlled(0)
    }));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(11420), 2)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(HEXPROOF)],
    }],
    ..CardRules::EMPTY
};
