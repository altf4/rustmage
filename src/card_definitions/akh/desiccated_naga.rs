// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter {
                subtype: Some("Liliana"),
                ..CountFilter::controlled(PLANESWALKER_KIND)
            }),
            1,
        ),
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
            one(TargetRule::OPPONENT),
            &[
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        )
    }],
    ..CardRules::EMPTY
};
