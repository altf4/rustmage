pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: LAND_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
        },
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::REACH,
    extras: &CardExtras {
        adventure_identity: Some("Grabby Giant // That's Mine"),
        adventure_spell: Some(Card(5216)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
