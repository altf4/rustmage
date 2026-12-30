pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND)),
        &[Instruction::EXILE],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::ANY)),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
