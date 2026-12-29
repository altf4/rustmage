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
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(2, TargetRule::LAND),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5239), 1)],
        ),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::NONE,
            &[Instruction::ScheduleOpponentAttackUntilNextTurn { ability: 1 }],
        ),
    ],
    ..CardRules::EMPTY
};
