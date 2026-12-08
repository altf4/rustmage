pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeKeywords {
            subtype: "Thopter",
            keywords: Keywords::HASTE,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromExile(&TriggerCondition::SpellCastOrLandPlayed),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(5266),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
