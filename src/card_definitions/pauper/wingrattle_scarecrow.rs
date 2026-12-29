pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::FLYING).when(StatValue::HasColor {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    color: ChoiceColor::Blue,
                }),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalDeathTrigger {
                condition: StatValue::HasColor {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    color: ChoiceColor::Black,
                },
                ability: 0,
            }],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::ReturnDeath(
            ReturnDeathFilter::SourceWithoutCounter(CounterKind::MinusOne),
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
    }],
    ..CardRules::EMPTY
};
