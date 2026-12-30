// Direct typed rules from pinned Oracle and XMage; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::EACH_END_STEP,
                guard: StepGuard::at_least(StatValue::CardsDrawnThisTurn, 3),
            },
            &[Instruction::create_tokens(Card(5457), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
            &[Instruction::draw(2)],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2])),
        &[Instruction::GrantSourceTriggerUntilEndOfTurn(1)],
    )],
    ..CardRules::EMPTY
};
