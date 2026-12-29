// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        )),
        one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        &[Instruction::ExileGraveyardTargetsCopyAsZombies {
            require_exile: false,
        }],
    )],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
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
        ),
        TriggeredAbility::dies(&[Instruction::ScheduleNextEndStepWithDepartedSource {
            ability: 2,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ReturnDelayedGraveyardObjectsToHand],
        ),
    ],
    ..CardRules::EMPTY
};
