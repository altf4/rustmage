// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::gain_life(1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
