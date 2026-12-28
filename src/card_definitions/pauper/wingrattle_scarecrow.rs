pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::HasColor {
                    filter: CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        other: false,
                        basic: false,
                        cards_only: false,
                    },
                    color: ChoiceColor::Blue,
                },
                keywords: Keywords::FLYING,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalDeathTrigger {
                condition: StatValue::HasColor {
                    filter: CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 1,
                        exclude: 0,
                        subtype: None,
                        other: false,
                        basic: false,
                        cards_only: false,
                    },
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
