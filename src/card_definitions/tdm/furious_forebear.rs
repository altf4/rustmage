// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
        },
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::White],
                ))],
                1,
            ),
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    )],
    ..CardRules::EMPTY
};
