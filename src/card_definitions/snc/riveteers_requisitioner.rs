// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 1,
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::SourceBlitzed,
                keywords: Keywords::HASTE,
            },
            StaticAbilityFragment::SourceConditionalDeathTrigger {
                condition: StatValue::SourceBlitzed,
                ability: 1,
            },
        ],
    }],
    extras: &CardExtras {
        blitz: Some(&BlitzSpec::fixed(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 2,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
