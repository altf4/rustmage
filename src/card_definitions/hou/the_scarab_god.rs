// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 1, 1, 0, 0, 0],
            generic: 2,
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        program: &[Instruction::ExileGraveyardTargetsCopyAsZombies {
            require_exile: false,
        }],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_UPKEEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::RememberCount(AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Zombie"),
                    ..CountFilter::controlled(0)
                }))),
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::RememberedCount),
                Instruction::ArrangeLibrary {
                    player: PlayerSet::Controller,
                    operation: LibraryArrangement::Scry,
                    amount: AmountValue::RememberedCount,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleNextEndStepWithDepartedSource { ability: 2 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedGraveyardObjectsToHand],
        },
    ],
    ..CardRules::EMPTY
};
