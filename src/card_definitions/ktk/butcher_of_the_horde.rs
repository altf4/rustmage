pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::ZERO
        },
        &[Instruction::ChooseGrantKeywords {
            subject: Subject::Source,
            choices: &[Keywords::VIGILANCE, Keywords::LIFELINK, Keywords::HASTE],
        }],
    )],
    ..CardRules::EMPTY
};
