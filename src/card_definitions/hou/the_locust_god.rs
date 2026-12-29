// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue, ChoiceColor::Red],
        )),
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: None,
            },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(17364),
                1,
            )],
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
