// The granted trigger belongs to the recipient and survives Sygg's departure.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CANT_BE_BLOCKED,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrTransforms,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GrantUntilEndTurn { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(
                &TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
            ),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_FIRST_MAIN,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: ManaCost {
                        colored: [1, 0, 0, 0, 0, 0],
                        generic: 0,
                    },
                    skip: 1,
                },
                Instruction::TransformSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
