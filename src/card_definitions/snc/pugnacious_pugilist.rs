// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensAttacking {
                token: Card::from_catalogue_id(7236),
                amount: AmountValue::Fixed(1),
                tapped: true,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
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
            generic: 3,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
