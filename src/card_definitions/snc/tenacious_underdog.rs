// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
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
    }],
    extras: &CardExtras {
        blitz: Some(&BlitzSpec {
            life: 2,
            from_graveyard: true,
            ..BlitzSpec::fixed(ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 2,
            })
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
