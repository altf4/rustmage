// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE.union(Keywords::LIFELINK),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::surveil(1)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::DistinctManaValues(CountFilter::in_your_graveyard(0)),
                5,
            ),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::may_pay_life(2, 1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
