pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::Investigate {
        players: PlayerSet::Controller,
        clue: Card(5296),
        amount: AmountValue::Fixed(2),
    }])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::ChooseGrantKeywords {
            subject: Subject::Source,
            choices: &[Keywords::VIGILANCE, Keywords::LIFELINK, Keywords::HEXPROOF],
        }],
    )],
    ..CardRules::EMPTY
};
