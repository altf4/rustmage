// Pinned Oracle and XMage behavior; gated pending integration and review.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::CreaturePowerAtLeast(4)),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Reflexive),
            &[Instruction::GrowDeclaredAttackers {
                power: 2,
                toughness: 2,
                keywords: Keywords::TRAMPLE,
            }],
        ),
    ],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(2),
                TargetPlan::up_to(2, TargetRule::LAND),
                &[Instruction::Untap(Subject::Targets)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-3),
                &[Instruction::create_tokens(Card(5239), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-4),
                &[Instruction::ScheduleOpponentAttackUntilNextTurn { ability: 1 }],
            )
        },
    ],
    ..CardRules::EMPTY
};
