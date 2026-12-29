const SPIRIT: Card = Card::from_catalogue_id(5477);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                tokens: Some(false),
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::create_tokens(SPIRIT, 1)],
    )],
    triggers: &[TriggeredAbility::dies(&[Instruction::create_tokens(
        SPIRIT, 3,
    )])],
    ..CardRules::EMPTY
};
