// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::CREATURE_DIES,
        &[Instruction::scry(1)],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
            4,
        ),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
            &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        )
    }],
    ..CardRules::EMPTY
};
