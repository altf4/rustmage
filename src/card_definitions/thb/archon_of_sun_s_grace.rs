pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledKindAndSubtypeKeywords {
            kind: 1,
            subtype: "Pegasus",
            keywords: Keywords::LIFELINK,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(10345),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
