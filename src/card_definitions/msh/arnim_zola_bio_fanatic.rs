// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
            2,
        ),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            &[Instruction::create_tapped_tokens(Card(5312), 1)],
        )
    }],
    ..CardRules::EMPTY
};
