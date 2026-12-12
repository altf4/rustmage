pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::MustBeBlocked],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::SourceConditionalKeywords {
                    condition: StatValue::SourceBlitzed,
                    keywords: Keywords::HASTE,
                },
                StaticAbilityFragment::SourceConditionalDeathTrigger {
                    condition: StatValue::SourceBlitzed,
                    ability: 0,
                },
            ],
        },
    ],
    extras: &CardExtras {
        blitz: Some(&BlitzSpec::fixed(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 3,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
