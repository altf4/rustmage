// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
        },
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Black],
                ))],
                1,
            ),
            Instruction::ReturnSource(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            ),
        ],
    )],
    ..CardRules::EMPTY
};
