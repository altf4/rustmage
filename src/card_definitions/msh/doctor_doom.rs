// Complete direct typed Oracle behavior; the source remains a permanent recipient.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::INDESTRUCTIBLE).when(StatValue::Sum(&[
                StatValue::CountAllKinds(CountFilter::controlled(CREATURE_KIND | ARTIFACT_KIND)),
                StatValue::Count(CountFilter {
                    subtype: Some("Plan"),
                    ..CountFilter::controlled(0)
                }),
            ])),
        )],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::MshDoombotToken, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1), Instruction::lose_life(1)],
        },
    ],
    ..CardRules::EMPTY
};
